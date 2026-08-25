// Módulo que define os tipos de dados fundamentais do sistema Amphion.
// Contém enumerações e estruturas para formatos, nivelamento de áudio, itens de mídia e configurações.

use serde::{Deserialize, Serialize};

// Retorna o valor padrão para a quantidade de downloads simultâneos na fila (1 por vez)
fn padrao_downloads_simultaneos() -> u32 {
    1
}

// Retorna o valor padrão para a quantidade de conversões FFmpeg simultâneas (trabalho de CPU)
fn padrao_conversoes_simultaneas() -> u32 {
    2
}

// Enumeração que define os formatos de saída suportados para download e conversão.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FormatoSaida {
    // Formato de áudio MP3 (comprimido com perdas, amplamente compatível)
    Mp3,
    // Formato de áudio M4A / AAC (alta qualidade em bitrates menores)
    M4a,
    // Formato de áudio FLAC (sem perdas de qualidade - lossless)
    Flac,
    // Formato de áudio WAV (áudio PCM não comprimido)
    Wav,
    // Formato de vídeo MP4 (áudio e vídeo combinados)
    Mp4,
}

// Enumeração que define as estratégias de ajuste e nivelamento de volume do áudio.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ModoNivelamento {
    // Nenhum ajuste de volume é aplicado
    Desativado,
    // Normalização padrão EBU R128 via filtro loudnorm do FFmpeg (alvo recomendado: -14 LUFS)
    NormalizacaoLoudnorm,
    // Aplicação de ganho ou atenuação fixa em decibéis (dB)
    GanhoFixoDecibeis,
}

// Estrutura que representa os metadados de uma única faixa de áudio ou vídeo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemMidia {
    // Identificador único do vídeo ou faixa no YouTube (ex: "dQw4w9WgXcQ")
    pub identificador: String,
    // Título original da mídia extraído do YouTube
    pub titulo_original: String,
    // Nome do canal ou artista que publicou a mídia
    pub nome_canal: String,
    // Duração total da mídia em segundos
    pub duracao_segundos: u64,
    // Endereço URL da imagem de capa / miniatura (thumbnail)
    pub url_miniatura: String,
    // Endereço URL completo da página original do vídeo
    pub url_original: String,
    // Flag que indica se o item está marcado para ser baixado
    pub selecionado_para_download: bool,
    // Posição ordinal do item caso faça parte de uma playlist (iniciando em 1)
    pub indice_na_playlist: Option<usize>,
    // Nome da playlist de origem deste item, carimbado no momento da análise do link.
    // Cada item carrega sua própria origem para permitir que itens de links diferentes
    // coexistam na mesma fila incremental sem perder a variável {playlist} do template.
    #[serde(default)]
    pub nome_playlist: Option<String>,
}

// Estrutura que encapsula o resultado da análise de um link (seja vídeo avulso ou playlist).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InformacaoLink {
    // Indica se o link analisado pertence a uma playlist/álbum ou a um vídeo individual
    pub eh_playlist: bool,
    // Título da playlist caso o link seja de uma playlist
    pub titulo_playlist: Option<String>,
    // Quantidade total de itens identificados no link
    pub total_itens: usize,
    // Lista contendo os itens de mídia detalhados
    pub itens: Vec<ItemMidia>,
}

// Estrutura que armazena todas as preferências e configurações de operação do usuário.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfiguracoesUsuario {
    // Caminho da pasta no sistema de arquivos onde os arquivos finais serão salvos
    pub diretorio_destino_padrao: String,
    // Formato de áudio/vídeo padrão selecionado para as conversões
    pub formato_padrao: FormatoSaida,
    // Máscara/template para compor o nome do arquivo final (ex: "{indice} - {canal} - {titulo}")
    pub template_nome_arquivo: String,
    // Estratégia de nivelamento de áudio a ser utilizada
    pub modo_nivelamento: ModoNivelamento,
    // Valor alvo de sonoridade integrada em LUFS para normalização (padrão comum: -14.0)
    pub valor_alvo_lufs: f32,
    // Valor de ganho ou corte em decibéis (dB) quando o modo for GanhoFixoDecibeis (padrão: 0.0)
    pub valor_ganho_db: f32,
    // Define se a imagem de capa (thumbnail) deve ser embutida no arquivo de áudio final
    pub embutir_capa: bool,
    // Define se metadados de tags ID3 (Título, Artista, Álbum) devem ser embutidos
    pub embutir_metadados: bool,
    // Quantidade de conexões concorrentes configuradas para o aria2c acelerar os downloads individuais
    pub numero_conexoes_aria2c: u32,
    // Quantidade máxima de itens sendo baixados simultaneamente na fila (1 a 5, padrão: 1)
    #[serde(default = "padrao_downloads_simultaneos")]
    pub downloads_simultaneos: u32,
    // Quantidade máxima de conversões FFmpeg simultâneas (trabalho de CPU, independente do download).
    // 0 significa "Automático": detectado em runtime via núcleos disponíveis, limitado a 1-4.
    #[serde(default = "padrao_conversoes_simultaneas")]
    pub conversoes_simultaneas: u32,
}

// Implementação de valores padrão (default) para as configurações do usuário.
impl Default for ConfiguracoesUsuario {
    // Cria uma instância de configurações com valores padrões recomendados e seguros.
    fn default() -> Self {
        ConfiguracoesUsuario {
            diretorio_destino_padrao: String::new(),
            formato_padrao: FormatoSaida::Mp3,
            template_nome_arquivo: String::from("{indice} - {canal} - {titulo}"),
            modo_nivelamento: ModoNivelamento::NormalizacaoLoudnorm,
            valor_alvo_lufs: -14.0,
            valor_ganho_db: 0.0,
            embutir_capa: true,
            embutir_metadados: true,
            numero_conexoes_aria2c: 16,
            downloads_simultaneos: 1,
            conversoes_simultaneas: 2,
        }
    }
}
