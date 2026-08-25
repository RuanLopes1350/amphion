// Módulo responsável pelo controle nativo da janela desktop (minimizar, maximizar, restaurar e fechar).

use tauri::Window;

// Comando Tauri: Minimiza a janela atual para a barra de tarefas do sistema operacional.
#[tauri::command]
pub fn minimizar_janela(janela: Window) -> Result<(), String> {
    janela.minimize().map_err(|erro| erro.to_string())
}

// Comando Tauri: Alterna o estado de maximização da janela (maximiza se normal, restaura se maximizada).
#[tauri::command]
pub fn alternar_maximizar_janela(janela: Window) -> Result<bool, String> {
    let maximizada = janela.is_maximized().map_err(|erro| erro.to_string())?;
    if maximizada {
        janela.unmaximize().map_err(|erro| erro.to_string())?;
        Ok(false)
    } else {
        janela.maximize().map_err(|erro| erro.to_string())?;
        Ok(true)
    }
}

// Comando Tauri: Encerra e fecha a janela da aplicação.
#[tauri::command]
pub fn fechar_janela(janela: Window) -> Result<(), String> {
    janela.close().map_err(|erro| erro.to_string())
}

// Comando Tauri: Verifica se a janela está atualmente maximizada.
#[tauri::command]
pub fn verificar_janela_maximizada(janela: Window) -> Result<bool, String> {
    janela.is_maximized().map_err(|erro| erro.to_string())
}

// Comando Tauri: Inicia o arraste da janela nativa ao pressionar o botão do mouse.
#[tauri::command]
pub fn iniciar_arraste_janela(janela: Window) -> Result<(), String> {
    janela.start_dragging().map_err(|erro| erro.to_string())
}
