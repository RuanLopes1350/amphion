// Módulo responsável pela orquestração completa dos downloads via yt-dlp e aria2c,
// com suporte a concorrência configurável (1 a 5 downloads simultâneos via Semaphore),
// cancelamento instantâneo de processos em execução, congelamento/retomada imediata (SIGSTOP/SIGCONT),
// retentativas automáticas (3 tentativas com 5s de intervalo) e controle individual por item.

use crate::comandos::processador_audio::processar_e_converter_midia;
use crate::modelos::{ConfiguracoesUsuario, EstagioDownload, FormatoSaida, ItemMidia, ProgressoDownload};
use crate::utils::{aplicar_template_nome, executar_comando_com_callback_linha, TipoBinario};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::Semaphore;

// Estrutura responsável por armazenar e sincronizar o estado da fila de downloads em tempo real.
// É um singleton gerenciado pelo Tauri durante toda a vida do aplicativo — a fila é persistente
// e incremental, então este estado nunca é "reiniciado" entre lotes, apenas consultado e ajustado.
pub struct GerenciadorEstadoFila {
    // Indica se o processamento da fila foi pausado temporariamente pelo usuário
    pub pausado: AtomicBool,
    // Sinalizador de cancelamento global de toda a fila
    pub cancelamento_global: AtomicBool,
    // Conjunto de identificadores de itens que foram cancelados individualmente
    pub itens_cancelados: Mutex<HashSet<String>>,
}

impl GerenciadorEstadoFila {
    // Cria uma nova instância com valores iniciais inativos
    pub fn novo() -> Self {
        GerenciadorEstadoFila {
            pausado: AtomicBool::new(false),
            cancelamento_global: AtomicBool::new(false),
            itens_cancelados: Mutex::new(HashSet::new()),
        }
    }

    // Reabilita a fila para receber e processar novos itens após um cancelamento global anterior
    // — chamado sempre que um novo lote é enfileirado, para que um "cancelar tudo" já resolvido
    // não bloqueie silenciosamente itens adicionados depois dele.
    pub fn reabilitar_para_novo_lote(&self) {
        self.cancelamento_global.store(false, Ordering::SeqCst);
    }

    // Pausa a execução dos próximos itens ou etapas da fila
    pub fn pausar(&self) {
        self.pausado.store(true, Ordering::SeqCst);
    }

    // Retoma a execução normal da fila
    pub fn retomar(&self) {
        self.pausado.store(false, Ordering::SeqCst);
    }

    // Verifica se a fila está atualmente em estado de pausa
    pub fn esta_pausado(&self) -> bool {
        self.pausado.load(Ordering::SeqCst)
    }

    // Sinaliza o cancelamento de todos os itens da fila que ainda não foram concluídos
    pub fn cancelar_global(&self) {
        self.cancelamento_global.store(true, Ordering::SeqCst);
        self.pausado.store(false, Ordering::SeqCst);
    }

    // Verifica se o cancelamento global foi solicitado
    pub fn foi_cancelado_global(&self) -> bool {
        self.cancelamento_global.load(Ordering::SeqCst)
    }

    // Marca um item específico como cancelado
    pub fn cancelar_item_individual(&self, identificador: &str) {
        if let Ok(mut conjunto) = self.itens_cancelados.lock() {
            conjunto.insert(identificador.to_string());
        }
    }

    // Remove a marcação de cancelamento de um item (usado na retentativa manual)
    pub fn remover_cancelamento_item(&self, identificador: &str) {
        if let Ok(mut conjunto) = self.itens_cancelados.lock() {
            conjunto.remove(identificador);
        }
    }

    // Verifica se um item específico foi cancelado (seja individualmente ou pelo cancelamento global)
    pub fn item_foi_cancelado(&self, identificador: &str) -> bool {
        if self.foi_cancelado_global() {
            return true;
        }
        if let Ok(conjunto) = self.itens_cancelados.lock() {
            return conjunto.contains(identificador);
        }
        false
    }
}

// Retorna a extensão de arquivo apropriada para o formato de saída selecionado.
fn obter_extensao_formato(formato: &FormatoSaida) -> &'static str {
    match formato {
        FormatoSaida::Mp3 => "mp3",
        FormatoSaida::M4a => "m4a",
        FormatoSaida::Flac => "flac",
        FormatoSaida::Wav => "wav",
        FormatoSaida::Mp4 => "mp4",
    }
}

// Resolve o limite efetivo de conversões FFmpeg simultâneas (trabalho de CPU), independente
// do limite de downloads simultâneos (trabalho de rede). O valor 0 significa "Automático":
// detectado via núcleos lógicos disponíveis, limitado a 1-4 para evitar contenção excessiva
// quando combinado com múltiplos downloads simultâneos.
fn resolver_limite_conversao(conversoes_simultaneas_config: u32) -> usize {
    if conversoes_simultaneas_config == 0 {
        let nucleos = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);
        nucleos.clamp(1, 4)
    } else {
        (conversoes_simultaneas_config as usize).clamp(1, 8)
    }
}

// Calcula quantas threads cada job individual do FFmpeg pode utilizar, dividindo os núcleos
// disponíveis pelo número de conversões simultâneas permitidas, para não disputar CPU entre si.
fn resolver_threads_por_job(limite_conversao: usize) -> usize {
    let nucleos = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    (nucleos / limite_conversao.max(1)).max(1)
}

// Determina o diretório de destino onde os arquivos finais devem ser salvos.
fn resolver_diretorio_destino(
    app_handle: &AppHandle,
    configuracoes: &ConfiguracoesUsuario,
) -> Result<PathBuf, String> {
    let caminho_configurado = configuracoes.diretorio_destino_padrao.trim();

    if !caminho_configurado.is_empty() {
        let path = PathBuf::from(caminho_configurado);
        if !path.exists() {
            fs::create_dir_all(&path).map_err(|erro| {
                format!(
                    "Não foi possível criar o diretório de destino informado ({:?}): {}",
                    path, erro
                )
            })?;
        }
        return Ok(path);
    }

    // Tenta obter o diretório Downloads do sistema operacional
    let diretorio_downloads = app_handle
        .path()
        .download_dir()
        .unwrap_or_else(|_| std::env::temp_dir());

    if !diretorio_downloads.exists() {
        fs::create_dir_all(&diretorio_downloads).map_err(|erro| {
            format!(
                "Não foi possível criar o diretório Downloads ({:?}): {}",
                diretorio_downloads, erro
            )
        })?;
    }

    Ok(diretorio_downloads)
}

// Localiza o arquivo de mídia baixado e a imagem de capa dentro do diretório temporário.
fn localizar_arquivos_temporarios(
    diretorio_temporario: &Path,
    identificador: &str,
) -> (Option<PathBuf>, Option<PathBuf>) {
    let mut arquivo_midia: Option<PathBuf> = None;
    let mut arquivo_capa: Option<PathBuf> = None;

    if let Ok(entradas) = fs::read_dir(diretorio_temporario) {
        for entrada in entradas.flatten() {
            let caminho = entrada.path();
            if !caminho.is_file() {
                continue;
            }

            let nome_arquivo = caminho
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            if nome_arquivo.starts_with(identificador) {
                let extensao = caminho
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_lowercase();

                if extensao == "jpg" || extensao == "jpeg" || extensao == "png" || extensao == "webp" {
                    arquivo_capa = Some(caminho);
                } else if extensao != "part" && extensao != "aria2" && extensao != "ytdl" {
                    arquivo_midia = Some(caminho);
                }
            }
        }
    }

    (arquivo_midia, arquivo_capa)
}

// Extrai a porcentagem e os detalhes de velocidade/tempo de uma linha de saída do yt-dlp.
fn extrair_dados_progresso_ytdlp(linha: &str) -> Option<(f64, String)> {
    let linha_limpa = linha.trim();
    if linha_limpa.starts_with("download-progress:") {
        let partes: Vec<&str> = linha_limpa["download-progress:".len()..].split('|').collect();
        if let Some(pct_str) = partes.first() {
            let pct_num = pct_str.trim().trim_end_matches('%').trim().parse::<f64>().ok()?;
            let velocidade = partes.get(1).map(|s| s.trim()).unwrap_or("").to_string();
            let eta = partes.get(2).map(|s| s.trim()).unwrap_or("");
            let detalhe = if !velocidade.is_empty() && !eta.is_empty() {
                format!("{} • ETA {}", velocidade, eta)
            } else if !velocidade.is_empty() {
                velocidade
            } else {
                String::new()
            };
            return Some((pct_num, detalhe));
        }
    } else if linha_limpa.starts_with("[download]") && linha_limpa.contains('%') {
        if let Some(pos_pct) = linha_limpa.find('%') {
            let sub = &linha_limpa[..pos_pct];
            if let Some(num_str) = sub.split_whitespace().last() {
                if let Ok(pct_num) = num_str.parse::<f64>() {
                    let detalhe = if let Some(pos_at) = linha_limpa.find("at") {
                        linha_limpa[pos_at..].trim().to_string()
                    } else {
                        String::new()
                    };
                    return Some((pct_num, detalhe));
                }
            }
        }
    }
    None
}

// Resultado da etapa de download: caminho do arquivo de mídia, capa opcional e a pasta
// temporária exclusiva do item (removida ao final da etapa de conversão).
type ResultadoEtapaDownload = (PathBuf, Option<PathBuf>, PathBuf);

// Executa a etapa de rede (download via yt-dlp/aria2c) de um item, do início até localizar
// os arquivos baixados na pasta temporária. Roda sob o semáforo de downloads simultâneos.
fn executar_etapa_download(
    app_handle: &AppHandle,
    estado: &GerenciadorEstadoFila,
    item: &ItemMidia,
    configuracoes: &ConfiguracoesUsuario,
    tentativa_atual: u32,
) -> Result<ResultadoEtapaDownload, String> {
    let id = &item.identificador;

    // 1. Verifica cancelamento antes de começar qualquer operação
    if estado.item_foi_cancelado(id) {
        return Err(String::from("Processamento cancelado pelo usuário."));
    }

    // 2. Notifica início do download com progresso inicial
    let texto_tentativa = if tentativa_atual > 1 {
        format!("Conectando (Tentativa {}/3)", tentativa_atual)
    } else {
        String::from("Conectando...")
    };

    let _ = app_handle.emit(
        "progresso-item",
        ProgressoDownload::novo(
            id.clone(),
            EstagioDownload::Conectando,
            &texto_tentativa,
            2.0,
            0.0,
            "Iniciando download",
        ),
    );

    // 3. Cria uma pasta temporária exclusiva para este item
    let diretorio_temp_item = std::env::temp_dir().join(format!("amphion_temp_{}", id));
    if !diretorio_temp_item.exists() {
        fs::create_dir_all(&diretorio_temp_item).map_err(|erro| {
            format!(
                "Falha ao criar diretório temporário ({:?}): {}",
                diretorio_temp_item, erro
            )
        })?;
    }

    // 4. Monta o template do caminho de saída no yt-dlp
    let template_saida_ytdlp = diretorio_temp_item
        .join(format!("{}.%(ext)s", id))
        .to_string_lossy()
        .to_string();

    let conexoes_str = configuracoes.numero_conexoes_aria2c.to_string();
    // --timeout/--connect-timeout: o aria2c usa 60s como default para ambos. Numa conexão
    // específica travada (CDN sob rate-limiting, por exemplo), isso significa até 60s de espera
    // por tentativa antes de retentar (5 tentativas por padrão) — o mesmo padrão de trava
    // silenciosa observado no yt-dlp. Reduzir para 10s aplica a mesma lógica aqui.
    let aria2c_args = format!(
        "aria2c:-s {} -x {} -k 2M --min-split-size=1M --timeout=10 --connect-timeout=10",
        conexoes_str, conexoes_str
    );

    // Aumenta o paralelismo de fragmentos DASH/HLS proporcionalmente ao número de conexões
    // configuradas para o aria2c, com um piso de 4 e teto de 16 para evitar excesso de handshakes.
    let fragmentos_concorrentes = (configuracoes.numero_conexoes_aria2c / 2).clamp(4, 16);

    let formato_extracao = if configuracoes.formato_padrao == FormatoSaida::Mp4 {
        "bv*[ext=mp4]+ba[ext=m4a]/b[ext=mp4]/best"
    } else {
        "ba[ext=m4a]/ba[ext=webm]/ba/b"
    };

    let mut argumentos_ytdlp: Vec<String> = vec![
        String::from("-f"),
        String::from(formato_extracao),
        String::from("--extractor-args"),
        String::from("youtube:player_client=android,web"),
        // Habilita Node.js para decifrar assinaturas quando disponível no sistema — não falha nem
        // atrasa nada quando ausente, o yt-dlp simplesmente ignora e segue sem ele.
        String::from("--js-runtimes"),
        String::from("node"),
        // Sem isso, o yt-dlp usa o timeout alto padrão do urllib3 (~20s) quando uma requisição
        // trava silenciosamente; como ele já retenta automaticamente (10x por padrão), um timeout
        // menor só faz cada tentativa travada custar bem menos, sem desistir mais cedo. Medido
        // empiricamente: sem isso o pior caso chegou a ~44s; com 10s, caiu para ~14s.
        String::from("--socket-timeout"),
        String::from("10"),
        String::from("--concurrent-fragments"),
        fragmentos_concorrentes.to_string(),
        String::from("--newline"),
        String::from("--progress-template"),
        String::from("download-progress:%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s"),
        String::from("--no-mtime"),
        String::from("--no-playlist"),
        String::from("--no-warnings"),
        String::from("--downloader"),
        String::from("aria2c"),
        String::from("--downloader-args"),
        aria2c_args,
    ];

    if configuracoes.embutir_capa {
        argumentos_ytdlp.push(String::from("--write-thumbnail"));
    }

    argumentos_ytdlp.push(String::from("-o"));
    argumentos_ytdlp.push(template_saida_ytdlp);
    argumentos_ytdlp.push(item.url_original.clone());

    // 5. Executa o download com suporte a cancelamento imediato, congelamento e captura de progresso em tempo real
    let checar_cancelamento_ytdlp = || estado.item_foi_cancelado(id);
    let checar_pausa_ytdlp = || estado.esta_pausado();

    let id_progresso = id.clone();
    let app_handle_progresso = app_handle.clone();
    let ao_receber_linha_ytdlp = move |linha: &str| {
        if let Some((porcentagem, detalhe)) = extrair_dados_progresso_ytdlp(linha) {
            let pct_valida = porcentagem.clamp(0.0, 100.0);
            // Mapeia 0%..100% do download para 5%..65% do progresso global da faixa
            let progresso_ponderado = (5.0 + (pct_valida * 0.60)) as f32;
            let texto_status = format!("Baixando ({:.0}%)", pct_valida);
            let _ = app_handle_progresso.emit(
                "progresso-item",
                ProgressoDownload::novo(
                    id_progresso.clone(),
                    EstagioDownload::Baixando,
                    &texto_status,
                    progresso_ponderado,
                    pct_valida as f32,
                    &detalhe,
                ),
            );
        }
    };

    let argumentos_refs: Vec<&str> = argumentos_ytdlp.iter().map(|s| s.as_str()).collect();

    let resultado_download = executar_comando_com_callback_linha(
        TipoBinario::YtDlp,
        &argumentos_refs,
        checar_cancelamento_ytdlp,
        checar_pausa_ytdlp,
        ao_receber_linha_ytdlp,
    );

    if estado.item_foi_cancelado(id) {
        let _ = fs::remove_dir_all(&diretorio_temp_item);
        return Err(String::from("Processamento cancelado pelo usuário."));
    }

    if let Err(erro_download) = resultado_download {
        let _ = fs::remove_dir_all(&diretorio_temp_item);
        return Err(format!("Falha no download via yt-dlp: {}", erro_download));
    }

    // Localiza os arquivos baixados na pasta temporária
    let (arquivo_midia, arquivo_capa) = localizar_arquivos_temporarios(&diretorio_temp_item, id);

    let caminho_origem = match arquivo_midia {
        Some(path) => path,
        None => {
            let _ = fs::remove_dir_all(&diretorio_temp_item);
            return Err(format!(
                "O arquivo de mídia baixado não foi encontrado na pasta temporária ({:?})",
                diretorio_temp_item
            ));
        }
    };

    Ok((caminho_origem, arquivo_capa, diretorio_temp_item))
}

// Executa a etapa de CPU (conversão e normalização via FFmpeg + finalização) de um item já
// baixado. Roda sob o semáforo de conversões simultâneas, independente do de downloads.
fn executar_etapa_conversao(
    app_handle: &AppHandle,
    estado: &GerenciadorEstadoFila,
    item: &ItemMidia,
    configuracoes: &ConfiguracoesUsuario,
    diretorio_destino: &Path,
    total_itens: usize,
    caminho_origem: PathBuf,
    arquivo_capa: Option<PathBuf>,
    diretorio_temp_item: PathBuf,
    threads_por_job: usize,
) -> Result<(), String> {
    let id = &item.identificador;
    let nome_playlist = item.nome_playlist.as_deref();

    // Limpa a pasta temporária ao sair da função, em qualquer caminho de retorno
    let _guarda_limpeza = ScopeGuardLimpeza {
        caminho: diretorio_temp_item.clone(),
    };

    // 1. Notifica o início da conversão e normalização EBU R128
    let _ = app_handle.emit(
        "progresso-item",
        ProgressoDownload::novo(
            id.clone(),
            EstagioDownload::Convertendo,
            "Convertendo áudio e tags",
            65.0,
            0.0,
            "FFmpeg",
        ),
    );

    // 2. Formata o nome final do arquivo com base no template e sanitização
    let nome_arquivo_sem_extensao = aplicar_template_nome(
        &configuracoes.template_nome_arquivo,
        item.indice_na_playlist,
        total_itens,
        &item.titulo_original,
        &item.nome_canal,
        nome_playlist,
    );

    let extensao = obter_extensao_formato(&configuracoes.formato_padrao);
    let nome_arquivo_completo = format!("{}.{}", nome_arquivo_sem_extensao, extensao);
    let caminho_final_destino = diretorio_destino.join(nome_arquivo_completo);

    // 3. Processa a mídia com FFmpeg passando checagem contínua de cancelamento, pausa e progresso real
    let checar_cancelamento_ffmpeg = || estado.item_foi_cancelado(id);
    let checar_pausa_ffmpeg = || estado.esta_pausado();

    let id_progresso = id.clone();
    let app_handle_progresso = app_handle.clone();
    let ao_progresso_ffmpeg = move |percentual_local: f32| {
        // Mapeia 0%..100% da conversão para 65%..95% do progresso global da faixa
        let progresso_ponderado = 65.0 + (percentual_local * 0.30);
        let _ = app_handle_progresso.emit(
            "progresso-item",
            ProgressoDownload::novo(
                id_progresso.clone(),
                EstagioDownload::Convertendo,
                &format!("Convertendo e normalizando ({:.0}%)", percentual_local),
                progresso_ponderado,
                percentual_local,
                "FFmpeg",
            ),
        );
    };

    let resultado_conversao = processar_e_converter_midia(
        &caminho_origem,
        arquivo_capa.as_deref(),
        &caminho_final_destino,
        &item.titulo_original,
        &item.nome_canal,
        nome_playlist,
        configuracoes,
        item.duracao_segundos,
        threads_por_job,
        checar_cancelamento_ffmpeg,
        checar_pausa_ffmpeg,
        ao_progresso_ffmpeg,
    );

    if estado.item_foi_cancelado(id) {
        if caminho_final_destino.exists() {
            let _ = fs::remove_file(&caminho_final_destino);
        }
        return Err(String::from("Processamento cancelado pelo usuário."));
    }

    if let Err(erro_conversao) = resultado_conversao {
        return Err(format!("Falha na conversão/normalização pelo FFmpeg: {}", erro_conversao));
    }

    // 4. Notifica a etapa final de finalização (limpeza de temporários já é feita pelo guard)
    let _ = app_handle.emit(
        "progresso-item",
        ProgressoDownload::novo(
            id.clone(),
            EstagioDownload::Finalizando,
            "Finalizando",
            95.0,
            50.0,
            "Gravando arquivo",
        ),
    );

    // 5. Notifica conclusão com 100% de sucesso
    let _ = app_handle.emit(
        "progresso-item",
        ProgressoDownload::novo(
            id.clone(),
            EstagioDownload::Concluido,
            "Concluído",
            100.0,
            100.0,
            "Pronto",
        ),
    );

    Ok(())
}

// Guarda de escopo simples que remove a pasta temporária do item ao sair de qualquer caminho
// de retorno (sucesso, erro ou cancelamento) da etapa de conversão.
struct ScopeGuardLimpeza {
    caminho: PathBuf,
}

impl Drop for ScopeGuardLimpeza {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.caminho);
    }
}

// Orquestra uma tentativa única de um item, executando a etapa de download sob o semáforo de
// rede e, em seguida, a etapa de conversão sob o semáforo de CPU — liberando cada permissão
// assim que sua respectiva etapa termina, permitindo que download e conversão de itens
// diferentes ocorram genuinamente em paralelo.
//
// `permissao_download_preadquirida`: quando presente, é usada em vez de disputar o semáforo aqui
// dentro. Isso existe porque a permissão precisa ser adquirida sequencialmente no worker da fila
// (antes de disparar esta tarefa), não dentro dela — senão múltiplas tarefas spawnadas quase ao
// mesmo tempo correm entre si pela vaga, e a ordem de início deixa de ser a ordem de chegada na
// fila (o runtime multi-thread do Tokio não garante que a tarefa spawnada primeiro seja a
// primeira a rodar). Retentativas (tentativa > 1) não recebem permissão pré-adquirida e disputam
// o semáforo normalmente, o que é aceitável pois já não fazem parte do lote inicial.
#[allow(clippy::too_many_arguments)]
async fn processar_tentativa_individual_async(
    app_handle: AppHandle,
    estado: Arc<GerenciadorEstadoFila>,
    item: ItemMidia,
    configuracoes: Arc<ConfiguracoesUsuario>,
    diretorio_destino: Arc<PathBuf>,
    total_itens: usize,
    tentativa_atual: u32,
    sem_download: Arc<Semaphore>,
    sem_conversao: Arc<Semaphore>,
    threads_por_job: usize,
    permissao_download_preadquirida: Option<tokio::sync::OwnedSemaphorePermit>,
) -> Result<(), String> {
    let id = item.identificador.clone();

    if estado.item_foi_cancelado(&id) {
        return Err(String::from("Processamento cancelado pelo usuário."));
    }

    // Etapa de download, sob o semáforo de rede
    let permissao_download = match permissao_download_preadquirida {
        Some(permissao) => permissao,
        None => sem_download
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| String::from("Falha ao adquirir permissão de download."))?,
    };

    let app_handle_dl = app_handle.clone();
    let estado_dl = estado.clone();
    let item_dl = item.clone();
    let configs_dl = configuracoes.clone();

    let resultado_download = tokio::task::spawn_blocking(move || {
        executar_etapa_download(&app_handle_dl, &estado_dl, &item_dl, &configs_dl, tentativa_atual)
    })
    .await
    .map_err(|e| format!("Falha de thread no Tokio: {}", e))?;

    // Libera o slot de rede assim que o download termina, antes de esperar pela conversão
    drop(permissao_download);

    let (caminho_origem, arquivo_capa, diretorio_temp_item) = resultado_download?;

    if estado.item_foi_cancelado(&id) {
        let _ = fs::remove_dir_all(&diretorio_temp_item);
        return Err(String::from("Processamento cancelado pelo usuário."));
    }

    // Etapa de conversão, sob o semáforo de CPU
    let permissao_conversao = sem_conversao
        .acquire()
        .await
        .map_err(|_| String::from("Falha ao adquirir permissão de conversão."))?;

    let app_handle_cv = app_handle.clone();
    let estado_cv = estado.clone();
    let item_cv = item.clone();
    let configs_cv = configuracoes.clone();
    let destino_cv = diretorio_destino.clone();

    let resultado_conversao = tokio::task::spawn_blocking(move || {
        executar_etapa_conversao(
            &app_handle_cv,
            &estado_cv,
            &item_cv,
            &configs_cv,
            &destino_cv,
            total_itens,
            caminho_origem,
            arquivo_capa,
            diretorio_temp_item,
            threads_por_job,
        )
    })
    .await
    .map_err(|e| format!("Falha de thread no Tokio: {}", e))?;

    drop(permissao_conversao);

    resultado_conversao
}

// Processa um item com até 3 retentativas automáticas e intervalo de 5 segundos entre tentativas.
//
// `permissao_download_inicial`: permissão de download já adquirida sequencialmente pelo worker da
// fila antes de disparar esta tarefa, garantindo que os itens comecem a baixar estritamente na
// ordem em que chegaram (ver comentário em `processar_tentativa_individual_async`). Usada apenas
// na primeira tentativa; retentativas adquirem sua própria permissão normalmente.
#[allow(clippy::too_many_arguments)]
async fn processar_item_com_retentativas(
    app_handle: AppHandle,
    estado: Arc<GerenciadorEstadoFila>,
    item: ItemMidia,
    configuracoes: Arc<ConfiguracoesUsuario>,
    diretorio_destino: Arc<PathBuf>,
    total_itens: usize,
    sem_download: Arc<Semaphore>,
    sem_conversao: Arc<Semaphore>,
    threads_por_job: usize,
    mut permissao_download_inicial: Option<tokio::sync::OwnedSemaphorePermit>,
) -> Result<(), String> {
    let id = &item.identificador;
    let mut ultimo_erro = String::new();

    for tentativa in 1..=3 {
        // 1. Verifica cancelamento antes da tentativa
        if estado.item_foi_cancelado(id) {
            let _ = app_handle.emit("progresso-item", ProgressoDownload::cancelado(id.clone()));
            return Ok(());
        }

        // 2. Aguarda enquanto a fila estiver pausada
        while estado.esta_pausado() {
            if estado.item_foi_cancelado(id) {
                let _ = app_handle.emit("progresso-item", ProgressoDownload::cancelado(id.clone()));
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }

        if estado.item_foi_cancelado(id) {
            let _ = app_handle.emit("progresso-item", ProgressoDownload::cancelado(id.clone()));
            return Ok(());
        }

        // 3. Executa a tentativa: etapa de download e etapa de conversão sob semáforos independentes
        let resultado = processar_tentativa_individual_async(
            app_handle.clone(),
            estado.clone(),
            item.clone(),
            configuracoes.clone(),
            diretorio_destino.clone(),
            total_itens,
            tentativa,
            sem_download.clone(),
            sem_conversao.clone(),
            threads_por_job,
            permissao_download_inicial.take(),
        )
        .await;

        match resultado {
            Ok(()) => {
                return Ok(());
            }
            Err(erro) => {
                ultimo_erro = erro;

                // Se o erro foi por cancelamento explícito, encerra sem retentar
                if estado.item_foi_cancelado(id) {
                    let _ = app_handle.emit("progresso-item", ProgressoDownload::cancelado(id.clone()));
                    return Ok(());
                }

                // Se ainda restarem tentativas, aguarda 5 segundos exibindo contagem regressiva
                if tentativa < 3 {
                    for segundo in (1..=5).rev() {
                        if estado.item_foi_cancelado(id) {
                            let _ = app_handle.emit("progresso-item", ProgressoDownload::cancelado(id.clone()));
                            return Ok(());
                        }

                        let _ = app_handle.emit(
                            "progresso-item",
                            ProgressoDownload::novo(
                                id.clone(),
                                EstagioDownload::Conectando,
                                &format!("Falha na tentativa {}/3. Retentando em {}s...", tentativa, segundo),
                                0.0,
                                0.0,
                                "Aguardando retentativa",
                            ),
                        );

                        tokio::time::sleep(Duration::from_secs(1)).await;
                    }
                }
            }
        }
    }

    // Se falhou todas as 3 tentativas e não foi cancelado, registra o erro definitivo
    if !estado.item_foi_cancelado(id) {
        let mensagem_final = format!(
            "Falha após 3 tentativas automáticas. Detalhes: {}",
            ultimo_erro
        );
        let _ = app_handle.emit(
            "progresso-item",
            ProgressoDownload::erro(id.clone(), mensagem_final.clone()),
        );
        return Err(mensagem_final);
    }

    Ok(())
}

// Um único item de trabalho já resolvido (destino, total_itens do lote de origem) esperando
// para ser consumido pelo worker persistente da fila.
pub(crate) struct TrabalhoFila {
    item: ItemMidia,
    configuracoes: Arc<ConfiguracoesUsuario>,
    diretorio_destino: Arc<PathBuf>,
    total_itens: usize,
}

// Canal de entrada da fila persistente de downloads. Gerenciado como estado global do Tauri:
// qualquer chamada a `enfileirar_itens` apenas envia trabalho para este canal — nunca cria uma
// nova fila do zero — o que é o que torna o processamento incremental (múltiplos links podem ser
// adicionados um a um, a qualquer momento, sem interromper o que já está em andamento).
pub struct RemetenteFilaDownload(pub(crate) tokio::sync::mpsc::UnboundedSender<TrabalhoFila>);

// Consome o canal indefinidamente, disparando cada item recebido como uma tarefa independente.
// Os semáforos de concorrência (rede e CPU) são criados uma única vez, na primeira mensagem
// recebida, e reutilizados por toda a vida da fila — é isso que garante que o limite de
// downloads/conversões simultâneas configurado pelo usuário vale para a fila inteira, não
// apenas para um lote isolado.
async fn executar_worker_fila_downloads(
    app_handle: AppHandle,
    estado: Arc<GerenciadorEstadoFila>,
    mut receptor: tokio::sync::mpsc::UnboundedReceiver<TrabalhoFila>,
) {
    let mut semaforos: Option<(Arc<Semaphore>, Arc<Semaphore>, usize)> = None;

    while let Some(trabalho) = receptor.recv().await {
        if estado.item_foi_cancelado(&trabalho.item.identificador) {
            let _ = app_handle.emit(
                "progresso-item",
                ProgressoDownload::cancelado(trabalho.item.identificador.clone()),
            );
            continue;
        }

        let (sem_download, sem_conversao, threads_por_job) = semaforos
            .get_or_insert_with(|| {
                let limite_download = trabalho.configuracoes.downloads_simultaneos.clamp(1, 5) as usize;
                let limite_conversao = resolver_limite_conversao(trabalho.configuracoes.conversoes_simultaneas);
                let threads_por_job = resolver_threads_por_job(limite_conversao);
                (
                    Arc::new(Semaphore::new(limite_download)),
                    Arc::new(Semaphore::new(limite_conversao)),
                    threads_por_job,
                )
            })
            .clone();

        // Adquire a permissão de download AQUI, sequencialmente no loop, antes de sequer disparar
        // a tarefa do item. Isso é essencial para a ordem de início ser FIFO: se a aquisição
        // acontecesse dentro da tarefa spawnada (como antes), várias tarefas disparadas quase
        // simultaneamente correriam entre si pela vaga, e o runtime multi-thread do Tokio não
        // garante que a primeira a ser spawnada seja a primeira a rodar — na prática, os itens
        // pareciam começar em ordem aleatória em vez de seguir a ordem da fila.
        let permissao_download = match sem_download.clone().acquire_owned().await {
            Ok(permissao) => permissao,
            Err(_) => continue,
        };

        let app_handle_item = app_handle.clone();
        let estado_item = estado.clone();

        // Dispara e não aguarda: o worker volta imediatamente a escutar o canal, permitindo que
        // itens recém-adicionados comecem a baixar mesmo enquanto outros ainda estão em andamento.
        tokio::spawn(async move {
            let _ = processar_item_com_retentativas(
                app_handle_item,
                estado_item,
                trabalho.item,
                trabalho.configuracoes,
                trabalho.diretorio_destino,
                trabalho.total_itens,
                sem_download,
                sem_conversao,
                threads_por_job,
                Some(permissao_download),
            )
            .await;
        });
    }
}

// Cria o canal da fila persistente e dispara seu worker em background. Chamado uma única vez,
// durante a inicialização do aplicativo (ver `lib.rs`), e o `RemetenteFilaDownload` retornado é
// registrado como estado gerenciado do Tauri para que os comandos possam enviar trabalho a ele.
pub fn criar_worker_fila_downloads(
    app_handle: AppHandle,
    estado: Arc<GerenciadorEstadoFila>,
) -> RemetenteFilaDownload {
    let (remetente, receptor) = tokio::sync::mpsc::unbounded_channel::<TrabalhoFila>();
    tauri::async_runtime::spawn(executar_worker_fila_downloads(app_handle, estado, receptor));
    RemetenteFilaDownload(remetente)
}

// Comando Tauri: Adiciona itens de mídia à fila persistente de downloads. Nunca substitui o que
// já está enfileirado — cada chamada apenas incrementa a fila existente, permitindo colar e
// iniciar múltiplos links em sequência sem interromper o processamento em andamento.
#[tauri::command]
pub async fn enfileirar_itens(
    app_handle: AppHandle,
    estado: State<'_, Arc<GerenciadorEstadoFila>>,
    remetente: State<'_, RemetenteFilaDownload>,
    itens: Vec<ItemMidia>,
    configuracoes: ConfiguracoesUsuario,
) -> Result<(), String> {
    let diretorio_destino = Arc::new(resolver_diretorio_destino(&app_handle, &configuracoes)?);
    let total_itens = itens.len();
    let configuracoes_arc = Arc::new(configuracoes);

    // Um novo lote chegando sempre reabilita a fila para processamento: um cancelamento global
    // anterior não deve "envenenar" itens adicionados depois dele.
    estado.reabilitar_para_novo_lote();

    for item in itens {
        if !item.selecionado_para_download {
            continue;
        }

        let _ = remetente.0.send(TrabalhoFila {
            item,
            configuracoes: configuracoes_arc.clone(),
            diretorio_destino: diretorio_destino.clone(),
            total_itens,
        });
    }

    Ok(())
}

// Comando Tauri: Retenta o download manual de um único item individual.
#[tauri::command]
pub async fn retentar_item_download(
    app_handle: AppHandle,
    estado: State<'_, Arc<GerenciadorEstadoFila>>,
    item: ItemMidia,
    configuracoes: ConfiguracoesUsuario,
) -> Result<(), String> {
    let diretorio_destino = Arc::new(resolver_diretorio_destino(&app_handle, &configuracoes)?);

    // Remove qualquer marcação de cancelamento anterior para este item
    estado.remover_cancelamento_item(&item.identificador);

    let estado_arc = estado.inner().clone();
    let limite_conversao = resolver_limite_conversao(configuracoes.conversoes_simultaneas);
    let threads_por_job = resolver_threads_por_job(limite_conversao);

    // Retentativa manual de um único item: executa isolada da fila principal, sem compartilhar
    // seus semáforos (mesmo comportamento imediato que já existia antes desta refatoração).
    let sem_download = Arc::new(Semaphore::new(1));
    let sem_conversao = Arc::new(Semaphore::new(1));

    let _ = processar_item_com_retentativas(
        app_handle,
        estado_arc,
        item,
        Arc::new(configuracoes),
        diretorio_destino,
        1,
        sem_download,
        sem_conversao,
        threads_por_job,
        None,
    )
    .await;

    Ok(())
}

// Comando Tauri: Pausa temporariamente a execução da fila de downloads e congela processos ativos.
#[tauri::command]
pub fn pausar_downloads(estado: State<'_, Arc<GerenciadorEstadoFila>>) -> Result<(), String> {
    estado.pausar();
    Ok(())
}

// Comando Tauri: Retoma a execução da fila de downloads pausada e descongela processos ativos.
#[tauri::command]
pub fn retomar_downloads(estado: State<'_, Arc<GerenciadorEstadoFila>>) -> Result<(), String> {
    estado.retomar();
    Ok(())
}

// Comando Tauri: Cancela o fluxo global de todos os downloads restantes.
#[tauri::command]
pub fn cancelar_todos_downloads(estado: State<'_, Arc<GerenciadorEstadoFila>>) -> Result<(), String> {
    estado.cancelar_global();
    Ok(())
}

// Comando Tauri: Cancela um único item específico da playlist em execução imediatamente.
#[tauri::command]
pub fn cancelar_item_download(
    estado: State<'_, Arc<GerenciadorEstadoFila>>,
    identificador_item: String,
) -> Result<(), String> {
    estado.cancelar_item_individual(&identificador_item);
    Ok(())
}
