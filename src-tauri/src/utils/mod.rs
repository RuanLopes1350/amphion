// Módulo raiz que organiza e reexporta as ferramentas utilitárias do sistema Amphion.

// Submódulo de formatação de nomes e templates
pub mod formatador_nomes;

// Submódulo de execução e resolução de binários CLI externos
pub mod executor_binarios;

// Submódulo de cálculos acústicos e fórmulas matemáticas de ganho
pub mod calculador_audio;

// Submódulo de varredura e leitura de diretórios de áudio
pub mod leitor_diretorio;

// Reexportações convenientes
pub use calculador_audio::{calcular_ganho_decibeis, calcular_ganho_modo_album, verificar_risco_clipping};
pub use executor_binarios::{
    executar_comando_com_callback_linha, executar_comando_com_cancelamento,
    executar_comando_com_controle, executar_comando_com_saida_completa, executar_comando_sincrono,
    resolver_caminho_binario, TipoBinario,
};
pub use formatador_nomes::{aplicar_template_nome, formatar_indice_com_zeros, sanitizar_nome_arquivo};
pub use leitor_diretorio::{arquivo_eh_audio_suportado, carregar_arquivos_soltos, escanear_diretorio_audio};
