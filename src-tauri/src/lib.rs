// Ponto de entrada principal da biblioteca Rust do Tauri para o aplicativo Amphion.
// Registra os módulos internos, gerencia o estado da fila de downloads e lote, e expõe os comandos IPC para o React.

// Módulo de modelos e estruturas de dados
pub mod modelos;

// Módulo de ferramentas utilitárias
pub mod utils;

// Módulo de comandos invocáveis pelo frontend
pub mod comandos;

use comandos::{
    alternar_maximizar_janela, analisar_metricas_lote, analisar_url, aplicar_normalizacao_lote,
    cancelar_item_download, cancelar_processamento_lote, cancelar_todos_downloads,
    carregar_configuracoes, criar_worker_fila_downloads, enfileirar_itens,
    escanear_arquivos_audio, fechar_janela, iniciar_arraste_janela, minimizar_janela,
    pausar_downloads, retentar_item_download, retomar_downloads, salvar_configuracoes,
    selecionar_arquivos_dialogo, selecionar_pasta_dialogo, selecionar_pasta_dialogo_normalizador,
    verificar_janela_maximizada, GerenciadorEstadoFila, GerenciadorEstadoLote,
};

use std::sync::Arc;
use tauri::Manager;

// Função principal de inicialização da aplicação Tauri Amphion.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let estado_fila = Arc::new(GerenciadorEstadoFila::novo());
    let estado_fila_worker = estado_fila.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(estado_fila)
        .manage(Arc::new(GerenciadorEstadoLote::novo()))
        .setup(move |app| {
            // Dispara o worker persistente da fila de downloads uma única vez, na inicialização
            // do aplicativo. Ele roda em background pela vida inteira do app, consumindo itens
            // enfileirados via o comando `enfileirar_itens` — é isso que torna a fila incremental
            // (adicionar itens nunca reinicia nem substitui o processamento em andamento).
            let remetente = criar_worker_fila_downloads(app.handle().clone(), estado_fila_worker);
            app.manage(remetente);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            analisar_url,
            salvar_configuracoes,
            carregar_configuracoes,
            enfileirar_itens,
            selecionar_pasta_dialogo,
            pausar_downloads,
            retomar_downloads,
            cancelar_todos_downloads,
            cancelar_item_download,
            retentar_item_download,
            escanear_arquivos_audio,
            selecionar_arquivos_dialogo,
            selecionar_pasta_dialogo_normalizador,
            analisar_metricas_lote,
            aplicar_normalizacao_lote,
            cancelar_processamento_lote,
            minimizar_janela,
            alternar_maximizar_janela,
            fechar_janela,
            verificar_janela_maximizada,
            iniciar_arraste_janela
        ])
        .run(tauri::generate_context!())
        .expect("Erro fatal ao inicializar o runtime da aplicação Tauri Amphion");
}
