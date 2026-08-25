// Módulo responsável pela localização segura e execução dos binários externos (yt-dlp, ffmpeg, aria2c),
// fornecendo suporte a cancelamento imediato (kill), congelamento/retomada de processos (SIGSTOP/SIGCONT)
// e captura integral de saídas padrão (stdout) e diagnósticas (stderr).

use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

// Enumeração que lista os binários auxiliares utilizados pela aplicação.
#[derive(Debug, Clone, Copy)]
pub enum TipoBinario {
    // Extrator de metadados e streams de mídia do YouTube
    YtDlp,
    // Transcodificador de áudio/vídeo e aplicação de filtros
    Ffmpeg,
    // Acelerador de download multi-thread
    Aria2c,
}

impl TipoBinario {
    // Retorna o nome base do executável de acordo com o sistema operacional atual.
    // No Windows acrescenta ".exe", no Linux/macOS mantém o nome simples.
    pub fn nome_executavel(&self) -> &'static str {
        #[cfg(target_os = "windows")]
        match self {
            TipoBinario::YtDlp => "yt-dlp.exe",
            TipoBinario::Ffmpeg => "ffmpeg.exe",
            TipoBinario::Aria2c => "aria2c.exe",
        }

        #[cfg(not(target_os = "windows"))]
        match self {
            TipoBinario::YtDlp => "yt-dlp",
            TipoBinario::Ffmpeg => "ffmpeg",
            TipoBinario::Aria2c => "aria2c",
        }
    }
}

use std::sync::OnceLock;

// Caches estáticos em memória para evitar varreduras repetidas de disco a cada invocação
static CACHE_CAMINHO_YTDLP: OnceLock<PathBuf> = OnceLock::new();
static CACHE_CAMINHO_FFMPEG: OnceLock<PathBuf> = OnceLock::new();
static CACHE_CAMINHO_ARIA2C: OnceLock<PathBuf> = OnceLock::new();

// Função interna que realiza a varredura em disco para encontrar o executável especificado
fn resolver_caminho_binario_disco(tipo: TipoBinario) -> PathBuf {
    let nome_arquivo = tipo.nome_executavel();

    // 1. Tenta buscar nos caminhos relativos ao diretório atual de trabalho
    if let Ok(diretorio_atual) = std::env::current_dir() {
        let caminhos_candidatos = [
            diretorio_atual.join("binaries").join(nome_arquivo),
            diretorio_atual.join("src-tauri").join("binaries").join(nome_arquivo),
            diretorio_atual.join("..").join("src-tauri").join("binaries").join(nome_arquivo),
            diretorio_atual.join("..").join("binaries").join(nome_arquivo),
        ];

        for caminho in &caminhos_candidatos {
            if caminho.exists() && caminho.is_file() {
                if let Ok(caminho_absoluto) = fs::canonicalize(caminho) {
                    return caminho_absoluto;
                }
                return caminho.clone();
            }
        }
    }

    // 2. Tenta buscar no diretório onde o executável da aplicação está instalado e em suas pastas de recursos
    if let Ok(caminho_executavel_atual) = std::env::current_exe() {
        if let Some(diretorio_pai) = caminho_executavel_atual.parent() {
            let caminhos_ao_lado = [
                diretorio_pai.join("binaries").join(nome_arquivo),
                diretorio_pai.join(nome_arquivo),
                diretorio_pai.join("resources").join("binaries").join(nome_arquivo),
                diretorio_pai.join("_up_").join("binaries").join(nome_arquivo),
                diretorio_pai.join("..").join("binaries").join(nome_arquivo),
                diretorio_pai.join("..").join("lib").join("Amphion").join("binaries").join(nome_arquivo),
                diretorio_pai.join("..").join("lib").join("amphion").join("binaries").join(nome_arquivo),
                diretorio_pai.join("..").join("lib").join("com.sharkroldev.amphion").join("binaries").join(nome_arquivo),
                diretorio_pai.join("..").join("share").join("Amphion").join("binaries").join(nome_arquivo),
                diretorio_pai.join("..").join("share").join("amphion").join("binaries").join(nome_arquivo),
            ];

            for caminho in &caminhos_ao_lado {
                if caminho.exists() && caminho.is_file() {
                    if let Ok(caminho_absoluto) = fs::canonicalize(caminho) {
                        return caminho_absoluto;
                    }
                    return caminho.clone();
                }
            }
        }
    }

    // 3. No Linux/macOS, verifica caminhos comuns de instalação do sistema e pacotes Debian / AppImage
    #[cfg(not(target_os = "windows"))]
    {
        let mut caminhos_sistema = vec![
            // Diretórios de recursos empacotados por pacotes .deb (Tauri padrão)
            PathBuf::from("/usr/lib/Amphion/binaries").join(nome_arquivo),
            PathBuf::from("/usr/lib/amphion/binaries").join(nome_arquivo),
            PathBuf::from("/usr/lib/com.sharkroldev.amphion/binaries").join(nome_arquivo),
            PathBuf::from("/usr/share/Amphion/binaries").join(nome_arquivo),
            PathBuf::from("/usr/share/amphion/binaries").join(nome_arquivo),
            PathBuf::from("/usr/local/lib/Amphion/binaries").join(nome_arquivo),
            PathBuf::from("/usr/local/lib/amphion/binaries").join(nome_arquivo),
            // Diretórios padrão de binários globais
            PathBuf::from("/usr/bin").join(nome_arquivo),
            PathBuf::from("/usr/local/bin").join(nome_arquivo),
            PathBuf::from("/opt/homebrew/bin").join(nome_arquivo),
        ];

        // Suporte para AppImage montado dinamicamente
        if let Ok(appdir) = std::env::var("APPDIR") {
            let appdir_path = PathBuf::from(appdir);
            caminhos_sistema.insert(0, appdir_path.join("usr/lib/Amphion/binaries").join(nome_arquivo));
            caminhos_sistema.insert(1, appdir_path.join("usr/lib/amphion/binaries").join(nome_arquivo));
            caminhos_sistema.insert(2, appdir_path.join("usr/bin/binaries").join(nome_arquivo));
            caminhos_sistema.insert(3, appdir_path.join("binaries").join(nome_arquivo));
        }

        for caminho in &caminhos_sistema {
            if caminho.exists() && caminho.is_file() {
                if let Ok(caminho_absoluto) = fs::canonicalize(caminho) {
                    return caminho_absoluto;
                }
                return caminho.clone();
            }
        }
    }

    // 4. Fallback: Retorna o nome simples para que o SO procure nas variáveis do PATH
    PathBuf::from(nome_arquivo)
}

// Localiza o caminho de um binário no sistema com cache estático em memória para máxima performance.
//
// Parâmetros:
// - tipo: O tipo de binário desejado (YtDlp, Ffmpeg, Aria2c).
//
// Retorno:
// - PathBuf apontando para o executável encontrado ou o nome do comando para busca no PATH.
pub fn resolver_caminho_binario(tipo: TipoBinario) -> PathBuf {
    match tipo {
        TipoBinario::YtDlp => CACHE_CAMINHO_YTDLP
            .get_or_init(|| resolver_caminho_binario_disco(tipo))
            .clone(),
        TipoBinario::Ffmpeg => CACHE_CAMINHO_FFMPEG
            .get_or_init(|| resolver_caminho_binario_disco(tipo))
            .clone(),
        TipoBinario::Aria2c => CACHE_CAMINHO_ARIA2C
            .get_or_init(|| resolver_caminho_binario_disco(tipo))
            .clone(),
    }
}

// Executa um comando externo monitorando continuamente condições de cancelamento e pausa,
// retornando ambas as saídas (stdout e stderr) em uma tupla estruturada.
//
// Parâmetros:
// - tipo: O tipo do binário a ser executado.
// - argumentos: Parâmetros da linha de comando.
// - verificar_cancelado: Função que retorna true se a execução deve ser abortada imediatamente.
// - verificar_pausado: Função que retorna true se o processo deve ser suspenso temporariamente.
//
// Retorno:
// - Ok((String, String)): Tupla contendo (texto_stdout, texto_stderr) caso termine com código 0.
// - Err(String): Mensagem de erro caso o processo falhe ou seja cancelado.
pub fn executar_comando_com_saida_completa<F, P>(
    tipo: TipoBinario,
    argumentos: &[&str],
    verificar_cancelado: F,
    verificar_pausado: P,
) -> Result<(String, String), String>
where
    F: Fn() -> bool,
    P: Fn() -> bool,
{
    let caminho_binario = resolver_caminho_binario(tipo);
    let nome_binario = tipo.nome_executavel();

    // Cria o comando
    let mut comando = Command::new(&caminho_binario);
    comando.args(argumentos);
    comando.stdout(Stdio::piped());
    comando.stderr(Stdio::piped());

    // No Windows, esconde a janela do console
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CRIAR_SEM_JANELA: u32 = 0x08000000;
        comando.creation_flags(CRIAR_SEM_JANELA);
    }

    // No Linux/Unix, cria o processo em seu próprio grupo para controlar toda a árvore de subprocessos
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        comando.process_group(0);
    }

    // Inicia o processo filho
    let mut processo_filho = comando.spawn().map_err(|erro| {
        format!(
            "Falha ao iniciar o executável '{}' (caminho: {:?}): {}. Verifique se o arquivo existe e possui permissão de execução.",
            nome_binario, caminho_binario, erro
        )
    })?;

    #[cfg(unix)]
    let pid = processo_filho.id();
    let mut processo_esta_suspenso = false;

    // Drena os pipes stdout e stderr em threads paralelas para evitar deadlocks de buffer do kernel do SO (64KB)
    let stdout_handle = processo_filho.stdout.take();
    let stderr_handle = processo_filho.stderr.take();

    let thread_stdout = std::thread::spawn(move || {
        let mut buffer = Vec::new();
        if let Some(mut stream) = stdout_handle {
            let _ = stream.read_to_end(&mut buffer);
        }
        buffer
    });

    let thread_stderr = std::thread::spawn(move || {
        let mut buffer = Vec::new();
        if let Some(mut stream) = stderr_handle {
            let _ = stream.read_to_end(&mut buffer);
        }
        buffer
    });

    // Loop de monitoramento de alta frequência (a cada 50ms)
    loop {
        // 1. Verifica cancelamento imediato
        if verificar_cancelado() {
            if processo_esta_suspenso {
                #[cfg(unix)]
                unsafe {
                    libc::kill(-(pid as i32), libc::SIGCONT);
                }
            }

            let _ = processo_filho.kill();

            #[cfg(unix)]
            unsafe {
                libc::kill(-(pid as i32), libc::SIGKILL);
            }

            let _ = processo_filho.wait();
            let _ = thread_stdout.join();
            let _ = thread_stderr.join();
            return Err(String::from("Processamento cancelado pelo usuário."));
        }

        // 2. Controle de Pausa e Retomada a nível de SO (SIGSTOP / SIGCONT)
        let deve_pausar = verificar_pausado();

        if deve_pausar && !processo_esta_suspenso {
            #[cfg(unix)]
            unsafe {
                libc::kill(-(pid as i32), libc::SIGSTOP);
            }
            processo_esta_suspenso = true;
        } else if !deve_pausar && processo_esta_suspenso {
            #[cfg(unix)]
            unsafe {
                libc::kill(-(pid as i32), libc::SIGCONT);
            }
            processo_esta_suspenso = false;
        }

        if processo_esta_suspenso {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }

        // 3. Verifica se o processo filho terminou
        match processo_filho.try_wait() {
            Ok(Some(status)) => {
                let bytes_stdout = thread_stdout.join().unwrap_or_default();
                let bytes_stderr = thread_stderr.join().unwrap_or_default();

                let texto_stdout = String::from_utf8_lossy(&bytes_stdout).to_string();
                let texto_stderr = String::from_utf8_lossy(&bytes_stderr).to_string();

                if status.success() {
                    return Ok((texto_stdout, texto_stderr));
                } else {
                    let codigo_saida = status.code().unwrap_or(-1);
                    return Err(format!(
                        "O comando '{}' encerrou com erro (código {}).\nDetalhes:\n{}",
                        nome_binario,
                        codigo_saida,
                        if !texto_stderr.trim().is_empty() {
                            texto_stderr.trim()
                        } else {
                            texto_stdout.trim()
                        }
                    ));
                }
            }
            Ok(None) => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(erro) => {
                let _ = processo_filho.kill();
                let _ = thread_stdout.join();
                let _ = thread_stderr.join();
                return Err(format!("Erro ao monitorar execução do comando '{}': {}", nome_binario, erro));
            }
        }
    }
}

// Executa um comando externo monitorando continuamente condições de cancelamento e pausa.
// Retorna a saída padrão stdout (ou stderr caso stdout seja vazio e stderr contenha dados como no FFmpeg).
pub fn executar_comando_com_controle<F, P>(
    tipo: TipoBinario,
    argumentos: &[&str],
    verificar_cancelado: F,
    verificar_pausado: P,
) -> Result<String, String>
where
    F: Fn() -> bool,
    P: Fn() -> bool,
{
    let (stdout, stderr) =
        executar_comando_com_saida_completa(tipo, argumentos, verificar_cancelado, verificar_pausado)?;

    if stdout.trim().is_empty() && !stderr.trim().is_empty() {
        Ok(stderr)
    } else {
        Ok(stdout)
    }
}

// Executa um comando externo monitorando apenas cancelamento
pub fn executar_comando_com_cancelamento<F>(
    tipo: TipoBinario,
    argumentos: &[&str],
    verificar_cancelado: F,
) -> Result<String, String>
where
    F: Fn() -> bool,
{
    executar_comando_com_controle(tipo, argumentos, verificar_cancelado, || false)
}

// Executa um comando externo com os argumentos fornecidos de forma síncrona simples
pub fn executar_comando_sincrono(tipo: TipoBinario, argumentos: &[&str]) -> Result<String, String> {
    executar_comando_com_controle(tipo, argumentos, || false, || false)
}

// Executa um comando externo monitorando cancelamento, pausa e entregando cada linha
// emitida no stdout/stderr em tempo real através de um callback síncrono.
pub fn executar_comando_com_callback_linha<F, P, L>(
    tipo: TipoBinario,
    argumentos: &[&str],
    verificar_cancelado: F,
    verificar_pausado: P,
    mut ao_receber_linha: L,
) -> Result<String, String>
where
    F: Fn() -> bool,
    P: Fn() -> bool,
    L: FnMut(&str),
{
    let caminho_binario = resolver_caminho_binario(tipo);
    let nome_binario = tipo.nome_executavel();

    let mut comando = Command::new(&caminho_binario);
    comando.args(argumentos);
    comando.stdout(Stdio::piped());
    comando.stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CRIAR_SEM_JANELA: u32 = 0x08000000;
        comando.creation_flags(CRIAR_SEM_JANELA);
    }

    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        comando.process_group(0);
    }

    let mut processo_filho = comando.spawn().map_err(|erro| {
        format!(
            "Falha ao iniciar o executável '{}' (caminho: {:?}): {}",
            nome_binario, caminho_binario, erro
        )
    })?;

    #[cfg(unix)]
    let pid = processo_filho.id();
    let mut processo_esta_suspenso = false;

    let stdout_handle = processo_filho.stdout.take();
    let stderr_handle = processo_filho.stderr.take();

    let (tx, rx) = mpsc::channel::<String>();

    let tx_stdout = tx.clone();
    let thread_stdout = std::thread::spawn(move || {
        let mut buffer_completo = Vec::new();
        if let Some(stream) = stdout_handle {
            let mut leitor = BufReader::new(stream);
            let mut linha_bytes = Vec::new();
            while let Ok(n) = leitor.read_until(b'\n', &mut linha_bytes) {
                if n == 0 {
                    break;
                }
                let linha_str = String::from_utf8_lossy(&linha_bytes).trim().to_string();
                if !linha_str.is_empty() {
                    let _ = tx_stdout.send(linha_str);
                }
                buffer_completo.extend_from_slice(&linha_bytes);
                linha_bytes.clear();
            }
        }
        buffer_completo
    });

    let thread_stderr = std::thread::spawn(move || {
        let mut buffer_completo = Vec::new();
        if let Some(stream) = stderr_handle {
            let mut leitor = BufReader::new(stream);
            let mut linha_bytes = Vec::new();
            while let Ok(n) = leitor.read_until(b'\n', &mut linha_bytes) {
                if n == 0 {
                    break;
                }
                let linha_str = String::from_utf8_lossy(&linha_bytes).trim().to_string();
                if !linha_str.is_empty() {
                    let _ = tx.send(linha_str);
                }
                buffer_completo.extend_from_slice(&linha_bytes);
                linha_bytes.clear();
            }
        }
        buffer_completo
    });

    loop {
        // Drena todas as linhas emitidas no canal
        while let Ok(linha) = rx.try_recv() {
            ao_receber_linha(&linha);
        }

        // 1. Verifica cancelamento
        if verificar_cancelado() {
            if processo_esta_suspenso {
                #[cfg(unix)]
                unsafe {
                    libc::kill(-(pid as i32), libc::SIGCONT);
                }
            }

            let _ = processo_filho.kill();

            #[cfg(unix)]
            unsafe {
                libc::kill(-(pid as i32), libc::SIGKILL);
            }

            let _ = processo_filho.wait();
            let _ = thread_stdout.join();
            let _ = thread_stderr.join();
            return Err(String::from("Processamento cancelado pelo usuário."));
        }

        // 2. Controle de Pausa e Retomada
        let deve_pausar = verificar_pausado();

        if deve_pausar && !processo_esta_suspenso {
            #[cfg(unix)]
            unsafe {
                libc::kill(-(pid as i32), libc::SIGSTOP);
            }
            processo_esta_suspenso = true;
        } else if !deve_pausar && processo_esta_suspenso {
            #[cfg(unix)]
            unsafe {
                libc::kill(-(pid as i32), libc::SIGCONT);
            }
            processo_esta_suspenso = false;
        }

        if processo_esta_suspenso {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }

        // 3. Verifica término do processo
        match processo_filho.try_wait() {
            Ok(Some(status)) => {
                let bytes_stdout = thread_stdout.join().unwrap_or_default();
                let bytes_stderr = thread_stderr.join().unwrap_or_default();

                while let Ok(linha) = rx.try_recv() {
                    ao_receber_linha(&linha);
                }

                let texto_stdout = String::from_utf8_lossy(&bytes_stdout).to_string();
                let texto_stderr = String::from_utf8_lossy(&bytes_stderr).to_string();

                if status.success() {
                    if texto_stdout.trim().is_empty() && !texto_stderr.trim().is_empty() {
                        return Ok(texto_stderr);
                    }
                    return Ok(texto_stdout);
                } else {
                    let codigo_saida = status.code().unwrap_or(-1);
                    return Err(format!(
                        "O comando '{}' encerrou com erro (código {}).\nDetalhes:\n{}",
                        nome_binario,
                        codigo_saida,
                        if !texto_stderr.trim().is_empty() {
                            texto_stderr.trim()
                        } else {
                            texto_stdout.trim()
                        }
                    ));
                }
            }
            Ok(None) => {
                std::thread::sleep(Duration::from_millis(30));
            }
            Err(erro) => {
                let _ = processo_filho.kill();
                let _ = thread_stdout.join();
                let _ = thread_stderr.join();
                return Err(format!("Erro ao monitorar execução do comando '{}': {}", nome_binario, erro));
            }
        }
    }
}
