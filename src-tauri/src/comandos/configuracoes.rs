// Módulo responsável pela persistência e recuperação das preferências do usuário em disco,
// além de integração com caixas de diálogo nativas do sistema operacional para seleção de diretórios.

use crate::modelos::ConfiguracoesUsuario;
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

// Nome do arquivo de persistência de configurações
const NOME_ARQUIVO_CONFIGURACOES: &str = "configuracoes_usuario.json";

// Obtém o caminho absoluto do arquivo de configurações no sistema de arquivos.
// Utiliza o diretório de dados do aplicativo fornecido pelo Tauri (`app_data_dir`).
// Se o diretório não existir, ele é criado automaticamente.
//
// Parâmetros:
// - app_handle: Referência para o gerenciador de estado da aplicação Tauri.
//
// Retorno:
// - Ok(PathBuf): Caminho do arquivo JSON pronto para leitura/escrita.
// - Err(String): Mensagem de erro caso o diretório não possa ser resolvido ou criado.
fn obter_caminho_arquivo_configuracoes(app_handle: &AppHandle) -> Result<PathBuf, String> {
    // Obtém o diretório de dados da aplicação (ex: ~/.local/share/com.sharkroldev.music-video-downloader)
    let mut diretorio_app = app_handle
        .path()
        .app_data_dir()
        .map_err(|erro| format!("Falha ao resolver o diretório de dados da aplicação: {}", erro))?;

    // Garante que o diretório pai existe
    if !diretorio_app.exists() {
        fs::create_dir_all(&diretorio_app)
            .map_err(|erro| format!("Falha ao criar o diretório de configurações ({:?}): {}", diretorio_app, erro))?;
    }

    diretorio_app.push(NOME_ARQUIVO_CONFIGURACOES);
    Ok(diretorio_app)
}

// Comando Tauri: Abre a janela nativa do sistema operacional para o usuário escolher uma pasta de destino.
//
// Retorno:
// - Ok(Some(String)): Caminho absoluto da pasta selecionada pelo usuário.
// - Ok(None): Usuário cancelou a seleção.
// - Err(String): Mensagem de erro caso o diálogo falhe.
#[tauri::command]
pub async fn selecionar_pasta_dialogo() -> Result<Option<String>, String> {
    let seletor = rfd::AsyncFileDialog::new()
        .set_title("Selecione a Pasta de Destino dos Downloads")
        .pick_folder()
        .await;

    Ok(seletor.map(|pasta| pasta.path().to_string_lossy().to_string()))
}

// Comando Tauri: Salva as configurações do usuário no arquivo JSON local.
//
// Parâmetros:
// - app_handle: Instância do AppHandle injetada automaticamente pelo Tauri.
// - configuracoes: Objeto com as novas configurações enviadas pelo frontend.
//
// Retorno:
// - Ok(()): Configurações salvas com sucesso.
// - Err(String): Mensagem detalhada em caso de falha na escrita do arquivo.
#[tauri::command]
pub fn salvar_configuracoes(
    app_handle: AppHandle,
    configuracoes: ConfiguracoesUsuario,
) -> Result<(), String> {
    let caminho_arquivo = obter_caminho_arquivo_configuracoes(&app_handle)?;

    // Serializa a struct para string JSON formatada (bonita / identada)
    let conteudo_json = serde_json::to_string_pretty(&configuracoes)
        .map_err(|erro| format!("Erro ao serializar as configurações para JSON: {}", erro))?;

    // Escreve o arquivo no disco
    fs::write(&caminho_arquivo, conteudo_json)
        .map_err(|erro| format!("Erro ao gravar o arquivo de configurações ({:?}): {}", caminho_arquivo, erro))?;

    Ok(())
}

// Comando Tauri: Carrega as configurações do usuário a partir do arquivo JSON local.
// Se o arquivo ainda não existir, inicializa e retorna as configurações padrão do sistema.
//
// Parâmetros:
// - app_handle: Instância do AppHandle injetada automaticamente pelo Tauri.
//
// Retorno:
// - Ok(ConfiguracoesUsuario): As preferências carregadas ou os valores padrão.
// - Err(String): Mensagem em caso de corrupção do arquivo JSON.
#[tauri::command]
pub fn carregar_configuracoes(app_handle: AppHandle) -> Result<ConfiguracoesUsuario, String> {
    let caminho_arquivo = obter_caminho_arquivo_configuracoes(&app_handle)?;

    // Se o arquivo ainda não existir, cria com os valores padrão e retorna
    if !caminho_arquivo.exists() {
        let configuracoes_padrao = ConfiguracoesUsuario::default();

        // Tenta salvar para que o arquivo já exista nas próximas execuções
        if let Ok(conteudo_padrao) = serde_json::to_string_pretty(&configuracoes_padrao) {
            let _ = fs::write(&caminho_arquivo, conteudo_padrao);
        }

        return Ok(configuracoes_padrao);
    }

    // Lê o conteúdo do arquivo
    let conteudo_json = fs::read_to_string(&caminho_arquivo)
        .map_err(|erro| format!("Erro ao ler o arquivo de configurações ({:?}): {}", caminho_arquivo, erro))?;

    // Deserializa o JSON para a struct
    let configuracoes: ConfiguracoesUsuario = serde_json::from_str(&conteudo_json)
        .map_err(|erro| format!("Erro ao interpretar o arquivo de configurações JSON: {}. O arquivo pode estar corrompido.", erro))?;

    Ok(configuracoes)
}
