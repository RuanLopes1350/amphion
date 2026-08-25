// Módulo raiz que organiza e expõe todos os comandos Tauri executáveis pelo frontend.

// Submódulo de análise e extração de links do YouTube
pub mod analisador_link;

// Submódulo de gerenciamento e persistência das configurações do usuário
pub mod configuracoes;

// Submódulo de processamento, conversão e normalização de mídia via FFmpeg
pub mod processador_audio;

// Submódulo de orquestração dos downloads, fila, retentativas e cancelamento
pub mod gerenciador_download;

// Submódulo de diagnóstico e medição acústica
pub mod analisador_acustico;

// Submódulo de normalização de volume em lote independente
pub mod normalizador_lote;

// Submódulo de controle de janela nativa
pub mod controle_janela;

// Reexportações dos comandos Tauri
pub use analisador_link::analisar_url;
pub use configuracoes::{carregar_configuracoes, salvar_configuracoes, selecionar_pasta_dialogo};
pub use controle_janela::{
    alternar_maximizar_janela, fechar_janela, iniciar_arraste_janela, minimizar_janela,
    verificar_janela_maximizada,
};
pub use gerenciador_download::{
    cancelar_item_download, cancelar_todos_downloads, criar_worker_fila_downloads,
    enfileirar_itens, pausar_downloads, retentar_item_download, retomar_downloads,
    GerenciadorEstadoFila, RemetenteFilaDownload,
};
pub use normalizador_lote::{
    analisar_metricas_lote, aplicar_normalizacao_lote, cancelar_processamento_lote,
    escanear_arquivos_audio, selecionar_arquivos_dialogo, selecionar_pasta_dialogo_normalizador,
    GerenciadorEstadoLote,
};
