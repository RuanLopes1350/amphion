// Módulo raiz que organiza e reexporta os modelos de dados da aplicação Amphion.

// Submódulo de tipos de mídia e configurações
pub mod tipos_midia;

// Submódulo de eventos de progresso e notificações
pub mod eventos;

// Submódulo de tipos e estruturas de normalização em lote
pub mod tipos_normalizacao;

// Reexportações convenientes
pub use eventos::{EstagioDownload, ProgressoDownload};
pub use tipos_midia::{
    ConfiguracoesUsuario, FormatoSaida, InformacaoLink, ItemMidia, ModoNivelamento,
};
pub use tipos_normalizacao::{
    EventoProgressoLote, ItemAudioLote, MetricasAcusticas, ModoCalculoGanho,
    ParametrosNormalizacaoLote, ResumoProcessamentoLote, StatusFaixaLote,
    EXTENSOES_AUDIO_SUPORTADAS,
};
