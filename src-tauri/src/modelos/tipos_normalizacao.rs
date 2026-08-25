// Módulo que define as estruturas de dados e enums para o Normalizador de Volume em Lote.
// Fornece tipos para diagnóstico acústico EBU R128 / LUFS, controle de lote e eventos em tempo real.

use serde::{Deserialize, Serialize};

// Lista de extensões de arquivos de áudio suportadas pelo scanner
pub const EXTENSOES_AUDIO_SUPORTADAS: &[&str] = &[
    "mp3", "m4a", "aac", "flac", "wav", "ogg", "opus", "wma"
];

// Define o estado atual de processamento de uma faixa individual na fila de lote
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum StatusFaixaLote {
    // Faixa carregada na tabela, aguardando início da análise
    Pendente,
    // Medição acústica (Passo 1) em andamento no FFmpeg
    Analisando,
    // Medição concluída e métricas disponíveis para visualização
    Analisado,
    // Aplicação da normalização linear (Passo 2) em andamento
    Normalizando,
    // Processamento concluído com sucesso
    Concluido,
    // Erro durante a medição ou normalização
    Falha(String),
}

// Define a estratégia de cálculo do ganho (individual ou homogeneizado)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ModoCalculoGanho {
    // Modo Faixa: Todas as faixas atingem rigorosamente o mesmo volume alvo final
    ModoFaixa,
    // Modo Álbum: Aplica o mesmo ganho fixo em todas as faixas com base na média do lote
    ModoAlbum,
}

// Armazena as métricas acústicas brutas retornadas pelo filtro loudnorm do FFmpeg
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetricasAcusticas {
    // Volume integrado medido em LUFS (Loudness Units relative to Full Scale)
    pub volume_integrado_lufs: f32,
    // Pico real máximo da onda sonora medido em dBTP (True Peak)
    pub pico_real_dbtp: f32,
    // Faixa dinâmica do áudio medida em LRA (Loudness Range)
    pub faixa_dinamica_lra: f32,
    // Limiar de silêncio relativo detectado na análise
    pub limiar_silencio: f32,
}

// Representa uma faixa de áudio carregada na tabela do normalizador
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemAudioLote {
    // Identificador único temporário na sessão (UUID ou hash do caminho)
    pub identificador: String,
    // Caminho absoluto do arquivo original no disco
    pub caminho_absoluto: String,
    // Nome do arquivo com extensão para exibição na tabela
    pub nome_arquivo: String,
    // Tamanho do arquivo em bytes
    pub tamanho_bytes: u64,
    // Duração estimada da faixa em segundos
    pub duracao_segundos: f64,
    // Métricas acústicas preenchidas após a execução do Passo 1
    pub metricas: Option<MetricasAcusticas>,
    // Ganho sugerido em dB baseado no volume alvo atual
    pub ganho_calculado_db: Option<f32>,
    // Indicador booleano de risco de distorção por ultrapassar o limite seguro em dBTP
    pub risco_clipping: bool,
    // Se o usuário selecionou este item para ser processado
    pub selecionado: bool,
    // Estado atual do ciclo de vida da faixa
    pub status: StatusFaixaLote,
}

// Parâmetros de configuração fornecidos pelo usuário para a rotina em lote
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParametrosNormalizacaoLote {
    // Volume alvo desejado em LUFS (Padrão: -14.0 LUFS)
    pub volume_alvo_lufs: f32,
    // Teto máximo de pico real permitido em dBTP (Padrão: -1.5 dBTP)
    pub pico_maximo_dbtp: f32,
    // Modo de cálculo de ganho (Faixa ou Álbum)
    pub modo_calculo: ModoCalculoGanho,
    // Se verdadeiro, substitui o arquivo original; se falso, grava na pasta de destino
    pub sobrescrever_originais: bool,
    // Caminho da pasta personalizada de saída (caso sobrescrever_originais seja falso)
    pub pasta_destino_personalizada: Option<String>,
    // Quantidade máxima de faixas analisadas/processadas simultaneamente
    pub limite_threads_paralelas: usize,
}

// Implementação de valores padrão recomendados para parâmetros de lote
impl Default for ParametrosNormalizacaoLote {
    fn default() -> Self {
        ParametrosNormalizacaoLote {
            volume_alvo_lufs: -14.0,
            pico_maximo_dbtp: -1.5,
            modo_calculo: ModoCalculoGanho::ModoFaixa,
            sobrescrever_originais: false,
            pasta_destino_personalizada: None,
            limite_threads_paralelas: 4,
        }
    }
}

// Payload de evento emitido pelo Tauri para atualizar o progresso de uma faixa em tempo real
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventoProgressoLote {
    // Identificador da faixa sendo atualizada
    pub identificador_item: String,
    // Etapa atual em execução
    pub status: StatusFaixaLote,
    // Percentual de conclusão da etapa atual (0.0 a 100.0)
    pub percentual: f32,
    // Mensagem de log ou detalhamento do erro (quando houver)
    pub mensagem: Option<String>,
    // Métricas acústicas emitidas assim que a faixa individual é medida
    pub metricas: Option<MetricasAcusticas>,
    // Ganho calculado em dB emitido em tempo real
    pub ganho_calculado_db: Option<f32>,
    // Indicador de risco de clipping emitido em tempo real
    pub risco_clipping: Option<bool>,
}

// Resumo final retornado após o encerramento do processamento do lote
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResumoProcessamentoLote {
    // Total de faixas selecionadas no lote
    pub total_itens: usize,
    // Quantidade de faixas normalizadas com sucesso
    pub itens_sucesso: usize,
    // Quantidade de faixas com falha
    pub itens_falha: usize,
    // Tempo total de execução em segundos
    pub tempo_total_segundos: f64,
}
