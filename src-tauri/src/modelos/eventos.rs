// Módulo que define as estruturas de eventos emitidas pelo backend para o frontend.
// Utilizado para atualizar a interface gráfica em tempo real sobre o estado dos downloads.

use serde::{Deserialize, Serialize};

// Define a fase atual do pipeline de processamento de um item de download, de forma tipada.
// Espelha o mesmo padrão já usado em StatusFaixaLote (normalizador em lote) para consistência no projeto.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum EstagioDownload {
    // Item aguardando na fila, ainda não iniciado
    NaFila,
    // Estabelecendo conexão / iniciando o processo do yt-dlp
    Conectando,
    // Download do arquivo de mídia em andamento via yt-dlp/aria2c
    Baixando,
    // Conversão e normalização de áudio em andamento via FFmpeg (mesmo passo do loudnorm)
    Convertendo,
    // Movendo o arquivo final para o destino e limpando temporários
    Finalizando,
    // Processamento concluído com sucesso
    Concluido,
    // Falha definitiva após todas as tentativas
    Erro,
    // Cancelado pelo usuário
    Cancelado,
}

// Estrutura que representa a atualização de progresso de um item individual na fila.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressoDownload {
    // Identificador único do item que está sendo processado
    pub identificador_item: String,
    // Fase tipada atual do pipeline, usada pelo frontend para desenhar o stepper visual
    pub estagio: EstagioDownload,
    // Etapa textual atual do processamento: "Baixando", "Convertendo", "Nivelando", "Concluído", "Erro"
    pub etapa_atual: String,
    // Percentual numérico concluído do processamento GLOBAL do item (0.0 a 100.0), ponderado entre as fases
    pub percentual_concluido: f32,
    // Percentual numérico concluído apenas da fase atual (0.0 a 100.0), para barras de progresso por etapa
    pub percentual_etapa: f32,
    // Texto descritivo da velocidade instantânea de download (ex: "5.2 MiB/s")
    pub velocidade_download: String,
    // Mensagem detalhada de erro caso ocorra alguma falha nesta etapa
    pub mensagem_erro: Option<String>,
}

impl ProgressoDownload {
    // Cria uma nova instância de progresso em andamento para um determinado item.
    pub fn novo(
        identificador_item: String,
        estagio: EstagioDownload,
        etapa_atual: &str,
        percentual: f32,
        percentual_etapa: f32,
        velocidade: &str,
    ) -> Self {
        ProgressoDownload {
            identificador_item,
            estagio,
            etapa_atual: etapa_atual.to_string(),
            percentual_concluido: percentual,
            percentual_etapa,
            velocidade_download: velocidade.to_string(),
            mensagem_erro: None,
        }
    }

    // Cria uma instância de progresso que sinaliza erro em um determinado item.
    pub fn erro(identificador_item: String, mensagem_erro: String) -> Self {
        ProgressoDownload {
            identificador_item,
            estagio: EstagioDownload::Erro,
            etapa_atual: String::from("Erro"),
            percentual_concluido: 0.0,
            percentual_etapa: 0.0,
            velocidade_download: String::from("0 B/s"),
            mensagem_erro: Some(mensagem_erro),
        }
    }

    // Cria uma instância de progresso que sinaliza cancelamento pelo usuário.
    pub fn cancelado(identificador_item: String) -> Self {
        ProgressoDownload {
            identificador_item,
            estagio: EstagioDownload::Cancelado,
            etapa_atual: String::from("Cancelado"),
            percentual_concluido: 0.0,
            percentual_etapa: 0.0,
            velocidade_download: String::from("0 B/s"),
            mensagem_erro: None,
        }
    }
}
