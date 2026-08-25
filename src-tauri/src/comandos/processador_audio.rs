// Módulo responsável pela conversão, transcodificação, nivelamento de áudio e aplicação de metadados via FFmpeg,
// com suporte a cancelamento e congelamento/retomada instantânea de processos.

use crate::modelos::{ConfiguracoesUsuario, FormatoSaida, ModoNivelamento};
use crate::utils::{executar_comando_com_callback_linha, TipoBinario};
use std::path::Path;

// Extrai o tempo já processado (em segundos) de uma linha da saída de progresso do FFmpeg
// (`-progress pipe:1`), que emite `out_time_us=<microssegundos>` a cada atualização
// (versões mais antigas emitem `out_time_ms=` com o mesmo significado de microssegundos).
fn extrair_tempo_processado_ffmpeg(linha: &str) -> Option<f64> {
    let linha_limpa = linha.trim();
    let valor_str = linha_limpa
        .strip_prefix("out_time_us=")
        .or_else(|| linha_limpa.strip_prefix("out_time_ms="))?;
    let microssegundos = valor_str.trim().parse::<f64>().ok()?;
    Some(microssegundos / 1_000_000.0)
}

// Converte e normaliza um arquivo de mídia baixado utilizando o FFmpeg de acordo com as configurações do usuário.
//
// Parâmetros:
// - caminho_origem: Caminho do arquivo bruto baixado pelo yt-dlp na pasta temporária.
// - caminho_capa_opcional: Caminho opcional da imagem de miniatura/capa baixada.
// - caminho_destino_final: Caminho completo onde o arquivo final processado deve ser gerado.
// - titulo: Título da faixa/mídia para gravar nos metadados.
// - artista: Nome do canal/artista para os metadados.
// - album: Nome opcional da playlist/álbum.
// - configuracoes: Preferências de formato, nivelamento e metadados.
// - duracao_total_segundos: Duração aproximada da faixa original, usada como denominador para
//   calcular o percentual real de progresso a partir da saída `-progress` do FFmpeg. Se 0, o
//   progresso granular não é calculado (chamador deve tratar como indeterminado).
// - threads_por_job: Número de threads que este processo FFmpeg pode usar. Deve ser calculado pelo
//   chamador como `nucleos_totais / conversoes_simultaneas` para evitar disputa de CPU quando
//   múltiplas conversões rodam ao mesmo tempo.
// - verificar_cancelado: Função que retorna true se o processo deve ser interrompido imediatamente.
// - verificar_pausado: Função que retorna true se o processo deve ser congelado temporariamente.
// - ao_progresso: Callback chamado a cada atualização de progresso do FFmpeg com o percentual (0-100).
//
// Retorno:
// - Ok(()): Conversão e processamento concluídos com sucesso.
// - Err(String): Mensagem explicativa em caso de erro ou cancelamento pelo usuário.
pub fn processar_e_converter_midia<F, P, PR>(
    caminho_origem: &Path,
    caminho_capa_opcional: Option<&Path>,
    caminho_destino_final: &Path,
    titulo: &str,
    artista: &str,
    album: Option<&str>,
    configuracoes: &ConfiguracoesUsuario,
    duracao_total_segundos: u64,
    threads_por_job: usize,
    verificar_cancelado: F,
    verificar_pausado: P,
    mut ao_progresso: PR,
) -> Result<(), String>
where
    F: Fn() -> bool,
    P: Fn() -> bool,
    PR: FnMut(f32),
{
    let mut argumentos: Vec<String> = Vec::new();

    // 1. Sobrescreve o arquivo de saída sem perguntar (-y) e reporta progresso legível em pipe:1.
    // O número de threads é limitado por job para não disputar CPU quando várias conversões
    // rodam ao mesmo tempo (ver `conversoes_simultaneas` em ConfiguracoesUsuario).
    argumentos.push(String::from("-y"));
    argumentos.push(String::from("-threads"));
    argumentos.push(threads_por_job.max(1).to_string());
    argumentos.push(String::from("-progress"));
    argumentos.push(String::from("pipe:1"));
    argumentos.push(String::from("-nostats"));

    // 2. Arquivo de entrada principal (áudio ou vídeo baixado)
    argumentos.push(String::from("-i"));
    argumentos.push(caminho_origem.to_string_lossy().to_string());

    // 3. Se configurado para embutir capa e houver arquivo de imagem de capa válido
    let embutir_capa_ativa = configuracoes.embutir_capa
        && caminho_capa_opcional.is_some()
        && (configuracoes.formato_padrao == FormatoSaida::Mp3
            || configuracoes.formato_padrao == FormatoSaida::Flac
            || configuracoes.formato_padrao == FormatoSaida::M4a);

    if embutir_capa_ativa {
        if let Some(caminho_capa) = caminho_capa_opcional {
            argumentos.push(String::from("-i"));
            argumentos.push(caminho_capa.to_string_lossy().to_string());
        }
    }

    // 4. Mapeamento de streams de áudio e imagem
    if embutir_capa_ativa {
        // Mapeia o stream de áudio do 1° arquivo (0:a) e a imagem do 2° arquivo (1:0)
        argumentos.push(String::from("-map"));
        argumentos.push(String::from("0:a"));
        argumentos.push(String::from("-map"));
        argumentos.push(String::from("1:0"));
    }

    // 5. Configuração dos filtros de áudio (Normalização Loudnorm ou Ganho Fixo)
    let mut filtros_audio: Vec<String> = Vec::new();

    match configuracoes.modo_nivelamento {
        ModoNivelamento::NormalizacaoLoudnorm => {
            // Filtro EBU R128 Loudnorm com alvo em LUFS customizável
            filtros_audio.push(format!(
                "loudnorm=I={:.1}:LRA=11:TP=-1.5",
                configuracoes.valor_alvo_lufs
            ));
        }
        ModoNivelamento::GanhoFixoDecibeis => {
            // Filtro de ganho ou atenuação em dB
            filtros_audio.push(format!("volume={:.1}dB", configuracoes.valor_ganho_db));
        }
        ModoNivelamento::Desativado => {
            // Nenhum filtro de áudio adicionado
        }
    }

    // Aplica a cadeia de filtros de áudio se houver algum configurado
    if !filtros_audio.is_empty() {
        argumentos.push(String::from("-af"));
        argumentos.push(filtros_audio.join(","));
    }

    // 6. Configuração dos codecs de saída de acordo com o FormatoSaida escolhido
    match configuracoes.formato_padrao {
        FormatoSaida::Mp3 => {
            argumentos.push(String::from("-c:a"));
            argumentos.push(String::from("libmp3lame"));
            argumentos.push(String::from("-b:a"));
            argumentos.push(String::from("320k"));

            if embutir_capa_ativa {
                // Utiliza o encoder mjpeg para garantir que qualquer formato de imagem seja embutido como JPEG no ID3v2
                argumentos.push(String::from("-c:v"));
                argumentos.push(String::from("mjpeg"));
                argumentos.push(String::from("-id3v2_version"));
                argumentos.push(String::from("3"));
                argumentos.push(String::from("-metadata:s:v"));
                argumentos.push(String::from("title=Album cover"));
                argumentos.push(String::from("-metadata:s:v"));
                argumentos.push(String::from("comment=Cover (front)"));
                argumentos.push(String::from("-disposition:v:0"));
                argumentos.push(String::from("attached_pic"));
            }
        }
        FormatoSaida::M4a => {
            argumentos.push(String::from("-c:a"));
            argumentos.push(String::from("aac"));
            argumentos.push(String::from("-b:a"));
            argumentos.push(String::from("256k"));

            if embutir_capa_ativa {
                argumentos.push(String::from("-c:v"));
                argumentos.push(String::from("mjpeg"));
                argumentos.push(String::from("-disposition:v:0"));
                argumentos.push(String::from("attached_pic"));
            }
        }
        FormatoSaida::Flac => {
            argumentos.push(String::from("-c:a"));
            argumentos.push(String::from("flac"));

            if embutir_capa_ativa {
                argumentos.push(String::from("-c:v"));
                argumentos.push(String::from("mjpeg"));
                argumentos.push(String::from("-disposition:v:0"));
                argumentos.push(String::from("attached_pic"));
            }
        }
        FormatoSaida::Wav => {
            argumentos.push(String::from("-c:a"));
            argumentos.push(String::from("pcm_s16le"));
        }
        FormatoSaida::Mp4 => {
            // Para vídeo MP4, mantém vídeo e reencoda áudio se necessário
            argumentos.push(String::from("-c:v"));
            argumentos.push(String::from("copy"));
            argumentos.push(String::from("-c:a"));
            argumentos.push(String::from("aac"));
            argumentos.push(String::from("-b:a"));
            argumentos.push(String::from("192k"));
        }
    }

    // 7. Injeção de metadados textuais (Título, Artista, Álbum)
    if configuracoes.embutir_metadados {
        argumentos.push(String::from("-metadata"));
        argumentos.push(format!("title={}", titulo));

        argumentos.push(String::from("-metadata"));
        argumentos.push(format!("artist={}", artista));

        if let Some(nome_album) = album {
            argumentos.push(String::from("-metadata"));
            argumentos.push(format!("album={}", nome_album));
        }
    }

    // 8. Arquivo de saída final
    argumentos.push(caminho_destino_final.to_string_lossy().to_string());

    // 9. Converte o vetor de String para &[&str] para chamar o executor com suporte a controle ativo
    let referencias_args: Vec<&str> = argumentos.iter().map(|s| s.as_str()).collect();

    let duracao_total_valida = duracao_total_segundos as f64;
    let ao_receber_linha_ffmpeg = move |linha: &str| {
        if duracao_total_valida <= 0.0 {
            return;
        }
        if let Some(tempo_processado) = extrair_tempo_processado_ffmpeg(linha) {
            let percentual = ((tempo_processado / duracao_total_valida) * 100.0).clamp(0.0, 100.0);
            ao_progresso(percentual as f32);
        }
    };

    executar_comando_com_callback_linha(
        TipoBinario::Ffmpeg,
        &referencias_args,
        verificar_cancelado,
        verificar_pausado,
        ao_receber_linha_ffmpeg,
    )?;

    Ok(())
}
