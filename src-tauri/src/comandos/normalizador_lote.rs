// Módulo de comandos Tauri para o Normalizador de Volume em Lote.
// Fornece diálogo de seleção de pastas/arquivos, escaneamento, diagnóstico acústico ultrarrápido sequencial (Passo 1),
// aplicação precisa da normalização linear em duas passagens via FFmpeg (Passo 2)
// e suporte a cancelamento atômico e instantâneo da execução a qualquer momento.

use crate::comandos::analisador_acustico::medir_arquivo_audio_rapido;
use crate::modelos::{
    EventoProgressoLote, ItemAudioLote, ModoCalculoGanho, ParametrosNormalizacaoLote,
    ResumoProcessamentoLote, StatusFaixaLote,
};
use crate::utils::{
    calcular_ganho_decibeis, calcular_ganho_modo_album, carregar_arquivos_soltos,
    escanear_diretorio_audio, executar_comando_com_cancelamento, verificar_risco_clipping,
    TipoBinario,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use tauri::{AppHandle, Emitter, State};

// Gerenciador de estado responsável por sincronizar o cancelamento do processamento em lote.
pub struct GerenciadorEstadoLote {
    pub cancelado: AtomicBool,
}

impl GerenciadorEstadoLote {
    // Cria uma nova instância com cancelamento inativo
    pub fn novo() -> Self {
        GerenciadorEstadoLote {
            cancelado: AtomicBool::new(false),
        }
    }

    // Reseta o estado para iniciar uma nova rotina
    pub fn resetar(&self) {
        self.cancelado.store(false, Ordering::SeqCst);
    }

    // Sinaliza o cancelamento imediato de qualquer operação ativa
    pub fn cancelar(&self) {
        self.cancelado.store(true, Ordering::SeqCst);
    }

    // Verifica se o cancelamento foi solicitado
    pub fn esta_cancelado(&self) -> bool {
        self.cancelado.load(Ordering::SeqCst)
    }
}

// Comando Tauri: Abre o seletor nativo de arquivos permitindo escolher múltiplos arquivos de áudio.
#[tauri::command]
pub async fn selecionar_arquivos_dialogo() -> Result<Option<Vec<String>>, String> {
    let arquivos_selecionados = rfd::AsyncFileDialog::new()
        .set_title("Selecione os Arquivos de Áudio para Normalizar")
        .add_filter(
            "Arquivos de Áudio",
            &["mp3", "m4a", "aac", "flac", "wav", "ogg", "opus", "wma"],
        )
        .pick_files()
        .await;

    match arquivos_selecionados {
        Some(handles) => {
            let caminhos: Vec<String> = handles
                .into_iter()
                .map(|handle| handle.path().to_string_lossy().to_string())
                .collect();
            Ok(Some(caminhos))
        }
        None => Ok(None),
    }
}

// Comando Tauri: Abre o seletor nativo de diretório para o normalizador em lote.
#[tauri::command]
pub async fn selecionar_pasta_dialogo_normalizador() -> Result<Option<String>, String> {
    let pasta_selecionada = rfd::AsyncFileDialog::new()
        .set_title("Selecione a Pasta de Músicas")
        .pick_folder()
        .await;

    match pasta_selecionada {
        Some(handle) => Ok(Some(handle.path().to_string_lossy().to_string())),
        None => Ok(None),
    }
}

// Comando Tauri: Escaneia uma pasta ou uma lista de arquivos avulsos e retorna os itens de áudio encontrados.
#[tauri::command]
pub async fn escanear_arquivos_audio(
    caminho_diretorio: Option<String>,
    arquivos_avulsos: Option<Vec<String>>,
) -> Result<Vec<ItemAudioLote>, String> {
    tokio::task::spawn_blocking(move || {
        if let Some(diretorio) = caminho_diretorio {
            let path = PathBuf::from(diretorio);
            if path.is_dir() {
                return Ok(escanear_diretorio_audio(&path));
            }
        }

        if let Some(arquivos) = arquivos_avulsos {
            return Ok(carregar_arquivos_soltos(&arquivos));
        }

        Ok(Vec::new())
    })
    .await
    .map_err(|e| format!("Falha de thread no escaneamento: {}", e))?
}

use std::sync::Arc;

// Comando Tauri: Cancela qualquer execução ativa no normalizador em lote.
#[tauri::command]
pub fn cancelar_processamento_lote(estado_lote: State<'_, Arc<GerenciadorEstadoLote>>) -> Result<(), String> {
    estado_lote.cancelar();
    Ok(())
}

// Comando Tauri: Executa o Diagnóstico Acústico (Passo 1) de forma estritamente sequencial (1 por 1, na ordem da tabela),
// emitindo o percentual exato e as métricas para a interface a cada faixa medida.
#[tauri::command]
pub async fn analisar_metricas_lote(
    app_handle: AppHandle,
    estado_lote: State<'_, Arc<GerenciadorEstadoLote>>,
    mut itens: Vec<ItemAudioLote>,
    volume_alvo_lufs: f32,
    _pico_maximo_dbtp: f32,
    modo_calculo: ModoCalculoGanho,
) -> Result<Vec<ItemAudioLote>, String> {
    estado_lote.resetar();
    let total = itens.len();

    for (posicao, item) in itens.iter_mut().enumerate() {
        if !item.selecionado {
            continue;
        }

        // Verifica cancelamento solicitado pelo usuário antes de iniciar o item
        if estado_lote.esta_cancelado() {
            let _ = app_handle.emit(
                "progresso-lote",
                EventoProgressoLote {
                    identificador_item: item.identificador.clone(),
                    status: StatusFaixaLote::Pendente,
                    percentual: 0.0,
                    mensagem: Some("Operação cancelada pelo usuário.".to_string()),
                    metricas: None,
                    ganho_calculado_db: None,
                    risco_clipping: None,
                },
            );
            break;
        }

        let percentual_inicio = ((posicao as f32) / (total as f32)) * 100.0;
        let mensagem_inicio = format!(
            "Medindo faixa {} de {}: '{}'...",
            posicao + 1,
            total,
            item.nome_arquivo
        );

        // Emite status de medição em andamento para a faixa atual
        let _ = app_handle.emit(
            "progresso-lote",
            EventoProgressoLote {
                identificador_item: item.identificador.clone(),
                status: StatusFaixaLote::Analisando,
                percentual: percentual_inicio,
                mensagem: Some(mensagem_inicio),
                metricas: None,
                ganho_calculado_db: None,
                risco_clipping: None,
            },
        );

        // Executa a medição da faixa atual
        let caminho = item.caminho_absoluto.clone();
        let resultado_medicao = medir_arquivo_audio_rapido(&caminho).await;

        if estado_lote.esta_cancelado() {
            break;
        }

        let percentual_concluido = (((posicao + 1) as f32) / (total as f32)) * 100.0;

        match resultado_medicao {
            Ok(metricas) => {
                let ganho = calcular_ganho_decibeis(metricas.volume_integrado_lufs, volume_alvo_lufs);
                let clipping = verificar_risco_clipping(metricas.pico_real_dbtp, ganho, -0.5);

                item.metricas = Some(metricas.clone());
                item.ganho_calculado_db = Some(ganho);
                item.risco_clipping = clipping;
                item.status = StatusFaixaLote::Analisado;

                // Emite imediatamente o evento com métricas completas para a linha da tabela e barra de progresso
                let _ = app_handle.emit(
                    "progresso-lote",
                    EventoProgressoLote {
                        identificador_item: item.identificador.clone(),
                        status: StatusFaixaLote::Analisado,
                        percentual: percentual_concluido,
                        mensagem: Some(format!(
                            "Concluído {} de {}: '{}' ({:.1} LUFS)",
                            posicao + 1,
                            total,
                            item.nome_arquivo,
                            metricas.volume_integrado_lufs
                        )),
                        metricas: Some(metricas),
                        ganho_calculado_db: Some(ganho),
                        risco_clipping: Some(clipping),
                    },
                );
            }
            Err(erro_msg) => {
                if erro_msg.contains("cancelado") {
                    break;
                }

                item.status = StatusFaixaLote::Falha(erro_msg.clone());
                let _ = app_handle.emit(
                    "progresso-lote",
                    EventoProgressoLote {
                        identificador_item: item.identificador.clone(),
                        status: StatusFaixaLote::Falha(erro_msg.clone()),
                        percentual: percentual_concluido,
                        mensagem: Some(erro_msg),
                        metricas: None,
                        ganho_calculado_db: None,
                        risco_clipping: None,
                    },
                );
            }
        }
    }

    // Se o modo for álbum, recalcula o ganho homogêneo com base na média de todas as faixas analisadas
    if modo_calculo == ModoCalculoGanho::ModoAlbum && !estado_lote.esta_cancelado() {
        let metricas_validas: Vec<crate::modelos::MetricasAcusticas> = itens
            .iter()
            .filter_map(|i| i.metricas.clone())
            .collect();

        if !metricas_validas.is_empty() {
            let ganho_album = calcular_ganho_modo_album(&metricas_validas, volume_alvo_lufs);

            for item in itens.iter_mut() {
                if let Some(ref metricas) = item.metricas {
                    item.ganho_calculado_db = Some(ganho_album);
                    item.risco_clipping =
                        verificar_risco_clipping(metricas.pico_real_dbtp, ganho_album, -0.5);

                    let _ = app_handle.emit(
                        "progresso-lote",
                        EventoProgressoLote {
                            identificador_item: item.identificador.clone(),
                            status: StatusFaixaLote::Analisado,
                            percentual: 100.0,
                            mensagem: None,
                            metricas: Some(metricas.clone()),
                            ganho_calculado_db: Some(ganho_album),
                            risco_clipping: Some(item.risco_clipping),
                        },
                    );
                }
            }
        }
    }

    Ok(itens)
}

// Determina o caminho de destino onde o arquivo normalizado deve ser gravado.
fn resolver_caminho_saida_normalizacao(
    caminho_origem: &Path,
    parametros: &ParametrosNormalizacaoLote,
) -> Result<PathBuf, String> {
    let nome_arquivo = caminho_origem
        .file_name()
        .ok_or_else(|| "Nome de arquivo inválido".to_string())?;

    if parametros.sobrescrever_originais {
        let diretorio_pai = caminho_origem
            .parent()
            .ok_or_else(|| "Diretório pai inválido".to_string())?;
        let nome_temp = format!(".amphion_norm_temp_{}", nome_arquivo.to_string_lossy());
        Ok(diretorio_pai.join(nome_temp))
    } else if let Some(ref pasta_custom) = parametros.pasta_destino_personalizada {
        let dir = PathBuf::from(pasta_custom);
        if !dir.exists() {
            fs::create_dir_all(&dir).map_err(|e| format!("Falha ao criar pasta de destino: {}", e))?;
        }
        Ok(dir.join(nome_arquivo))
    } else {
        let diretorio_pai = caminho_origem
            .parent()
            .ok_or_else(|| "Diretório pai inválido".to_string())?;
        let subpasta_segura = diretorio_pai.join("_Normalizadas");
        if !subpasta_segura.exists() {
            fs::create_dir_all(&subpasta_segura)
                .map_err(|e| format!("Falha ao criar subpasta '_Normalizadas': {}", e))?;
        }
        Ok(subpasta_segura.join(nome_arquivo))
    }
}

// Executa a aplicação precisa da normalização linear em um arquivo com base nas métricas medidas no Passo 1.
fn processar_normalizacao_faixa<F>(
    caminho_origem: &Path,
    caminho_destino_temp: &Path,
    metricas: &crate::modelos::MetricasAcusticas,
    parametros: &ParametrosNormalizacaoLote,
    verificar_cancelado: F,
) -> Result<(), String>
where
    F: Fn() -> bool,
{
    let filtro_loudnorm_passo2 = format!(
        "loudnorm=I={:.1}:TP={:.1}:LRA={:.1}:measured_I={:.2}:measured_TP={:.2}:measured_LRA={:.2}:measured_thresh={:.2}:linear=true",
        parametros.volume_alvo_lufs,
        parametros.pico_maximo_dbtp,
        metricas.faixa_dinamica_lra,
        metricas.volume_integrado_lufs,
        metricas.pico_real_dbtp,
        metricas.faixa_dinamica_lra,
        metricas.limiar_silencio
    );

    let mut argumentos = vec![
        "-y",
        "-threads",
        "0",
        "-i",
        caminho_origem.to_str().unwrap_or_default(),
        "-af",
        &filtro_loudnorm_passo2,
        "-map_metadata",
        "0",
        "-id3v2_version",
        "3",
    ];

    let extensao = caminho_origem
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();

    if extensao == "mp3" {
        argumentos.push("-c:a");
        argumentos.push("libmp3lame");
        argumentos.push("-b:a");
        argumentos.push("320k");
    } else if extensao == "flac" {
        argumentos.push("-c:a");
        argumentos.push("flac");
    } else if extensao == "m4a" || extensao == "aac" {
        argumentos.push("-c:a");
        argumentos.push("aac");
        argumentos.push("-b:a");
        argumentos.push("256k");
    } else if extensao == "wav" {
        argumentos.push("-c:a");
        argumentos.push("pcm_s16le");
    } else if extensao == "ogg" {
        argumentos.push("-c:a");
        argumentos.push("libvorbis");
    } else if extensao == "opus" {
        argumentos.push("-c:a");
        argumentos.push("libopus");
    }

    argumentos.push(caminho_destino_temp.to_str().unwrap_or_default());

    let resultado = executar_comando_com_cancelamento(
        TipoBinario::Ffmpeg,
        &argumentos,
        verificar_cancelado,
    );

    match resultado {
        Ok(_) => Ok(()),
        Err(erro) => {
            if caminho_destino_temp.exists() {
                let _ = fs::remove_file(caminho_destino_temp);
            }
            Err(format!("Erro na normalização pelo FFmpeg: {}", erro))
        }
    }
}

// Comando Tauri: Aplica a normalização de volume equalizado em lote (Passo 2) de forma sequencial estrita.
#[tauri::command]
pub async fn aplicar_normalizacao_lote(
    app_handle: AppHandle,
    estado_lote: State<'_, Arc<GerenciadorEstadoLote>>,
    itens: Vec<ItemAudioLote>,
    parametros: ParametrosNormalizacaoLote,
) -> Result<ResumoProcessamentoLote, String> {
    estado_lote.resetar();
    let inicio_tempo = Instant::now();
    let total = itens.len();
    let mut sucessos = 0;
    let mut falhas = 0;

    for (posicao, item) in itens.iter().enumerate() {
        if !item.selecionado {
            continue;
        }

        if estado_lote.esta_cancelado() {
            let _ = app_handle.emit(
                "progresso-lote",
                EventoProgressoLote {
                    identificador_item: item.identificador.clone(),
                    status: StatusFaixaLote::Pendente,
                    percentual: 0.0,
                    mensagem: Some("Operação cancelada pelo usuário.".to_string()),
                    metricas: None,
                    ganho_calculado_db: None,
                    risco_clipping: None,
                },
            );
            break;
        }

        let metricas = match item.metricas {
            Some(ref m) => m.clone(),
            None => {
                falhas += 1;
                let _ = app_handle.emit(
                    "progresso-lote",
                    EventoProgressoLote {
                        identificador_item: item.identificador.clone(),
                        status: StatusFaixaLote::Falha("Métricas acústicas não foram medidas no Passo 1.".to_string()),
                        percentual: (((posicao + 1) as f32) / (total as f32)) * 100.0,
                        mensagem: Some("Execute o Passo 1 primeiro.".to_string()),
                        metricas: None,
                        ganho_calculado_db: None,
                        risco_clipping: None,
                    },
                );
                continue;
            }
        };

        let percentual_inicio = ((posicao as f32) / (total as f32)) * 100.0;
        let _ = app_handle.emit(
            "progresso-lote",
            EventoProgressoLote {
                identificador_item: item.identificador.clone(),
                status: StatusFaixaLote::Normalizando,
                percentual: percentual_inicio,
                mensagem: Some(format!(
                    "Aplicando ganho na faixa {} de {}: '{}'...",
                    posicao + 1,
                    total,
                    item.nome_arquivo
                )),
                metricas: Some(metricas.clone()),
                ganho_calculado_db: item.ganho_calculado_db,
                risco_clipping: Some(item.risco_clipping),
            },
        );

        let caminho_origem = PathBuf::from(&item.caminho_absoluto);
        let caminho_saida_resultado = resolver_caminho_saida_normalizacao(&caminho_origem, &parametros);

        let caminho_saida = match caminho_saida_resultado {
            Ok(p) => p,
            Err(e) => {
                falhas += 1;
                let _ = app_handle.emit(
                    "progresso-lote",
                    EventoProgressoLote {
                        identificador_item: item.identificador.clone(),
                        status: StatusFaixaLote::Falha(e.clone()),
                        percentual: (((posicao + 1) as f32) / (total as f32)) * 100.0,
                        mensagem: Some(e),
                        metricas: None,
                        ganho_calculado_db: None,
                        risco_clipping: None,
                    },
                );
                continue;
            }
        };

        let params_clone = parametros.clone();
        let origem_clone = caminho_origem.clone();
        let saida_clone = caminho_saida.clone();
        let metricas_processamento = metricas.clone();

        let resultado = tokio::task::spawn_blocking(move || {
            processar_normalizacao_faixa(
                &origem_clone,
                &saida_clone,
                &metricas_processamento,
                &params_clone,
                || false,
            )
        })
        .await
        .map_err(|e| format!("Erro de thread: {}", e))?;

        if estado_lote.esta_cancelado() {
            if caminho_saida.exists() {
                let _ = fs::remove_file(&caminho_saida);
            }
            break;
        }

        let percentual_fim = (((posicao + 1) as f32) / (total as f32)) * 100.0;

        match resultado {
            Ok(()) => {
                if parametros.sobrescrever_originais {
                    if let Err(erro_rename) = fs::rename(&caminho_saida, &caminho_origem) {
                        falhas += 1;
                        let msg = format!("Falha ao substituir arquivo original: {}", erro_rename);
                        let _ = app_handle.emit(
                            "progresso-lote",
                            EventoProgressoLote {
                                identificador_item: item.identificador.clone(),
                                status: StatusFaixaLote::Falha(msg.clone()),
                                percentual: percentual_fim,
                                mensagem: Some(msg),
                                metricas: None,
                                ganho_calculado_db: None,
                                risco_clipping: None,
                            },
                        );
                        continue;
                    }
                }

                sucessos += 1;
                let _ = app_handle.emit(
                    "progresso-lote",
                    EventoProgressoLote {
                        identificador_item: item.identificador.clone(),
                        status: StatusFaixaLote::Concluido,
                        percentual: percentual_fim,
                        mensagem: Some(format!(
                            "Concluída {} de {}: '{}'",
                            posicao + 1,
                            total,
                            item.nome_arquivo
                        )),
                        metricas: Some(metricas),
                        ganho_calculado_db: item.ganho_calculado_db,
                        risco_clipping: Some(item.risco_clipping),
                    },
                );
            }
            Err(erro_msg) => {
                if erro_msg.contains("cancelado") {
                    if caminho_saida.exists() {
                        let _ = fs::remove_file(&caminho_saida);
                    }
                    break;
                }

                falhas += 1;
                let _ = app_handle.emit(
                    "progresso-lote",
                    EventoProgressoLote {
                        identificador_item: item.identificador.clone(),
                        status: StatusFaixaLote::Falha(erro_msg.clone()),
                        percentual: percentual_fim,
                        mensagem: Some(erro_msg),
                        metricas: None,
                        ganho_calculado_db: None,
                        risco_clipping: None,
                    },
                );
            }
        }
    }

    Ok(ResumoProcessamentoLote {
        total_itens: total,
        itens_sucesso: sucessos,
        itens_falha: falhas,
        tempo_total_segundos: inicio_tempo.elapsed().as_secs_f64(),
    })
}
