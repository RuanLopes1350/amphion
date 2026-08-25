// Arquivo de tipos TypeScript que espelha as estruturas e enumerações do backend Rust Amphion.
// Garante consistência e tipagem segura na comunicação via Tauri invoke e eventos.

// Formatos de saída suportados pelo sistema de download e conversão
export type FormatoSaida = "mp3" | "m4a" | "flac" | "wav" | "mp4";

// Modos de ajuste e normalização de volume de áudio
export type ModoNivelamento = "desativado" | "normalizacao_loudnorm" | "ganho_fixo_decibeis";

// Fase tipada atual do pipeline de processamento de um item (download → conversão → finalização)
export type EstagioDownload =
  | "na_fila"
  | "conectando"
  | "baixando"
  | "convertendo"
  | "finalizando"
  | "concluido"
  | "erro"
  | "cancelado";

// Representa os metadados de uma única faixa ou vídeo
export interface ItemMidia {
  // Identificador único do vídeo no YouTube (ex: "dQw4w9WgXcQ")
  identificador: string;
  // Título original da mídia
  titulo_original: string;
  // Nome do canal ou criador de conteúdo
  nome_canal: string;
  // Duração total em segundos
  duracao_segundos: number;
  // URL da imagem de miniatura (thumbnail)
  url_miniatura: string;
  // URL completa original do vídeo
  url_original: string;
  // Indica se a faixa está selecionada para download na interface
  selecionado_para_download: boolean;
  // Posição ordinal na playlist caso faça parte de uma lista
  indice_na_playlist?: number | null;
  // Nome da playlist de origem, carimbado no momento da análise do link — cada item carrega sua
  // própria origem para que itens de links diferentes coexistam na mesma fila incremental.
  nome_playlist?: string | null;
}

// Representa o resultado da análise de um link (individual ou playlist)
export interface InformacaoLink {
  // Indica se a URL analisada é uma playlist/álbum ou vídeo individual
  eh_playlist: boolean;
  // Título da playlist caso o link seja uma lista de reprodução
  titulo_playlist?: string | null;
  // Quantidade total de itens encontrados
  total_itens: number;
  // Lista de itens extraídos da URL
  itens: ItemMidia[];
}

// Configurações persistidas do usuário
export interface ConfiguracoesUsuario {
  // Caminho da pasta de destino onde os arquivos serão salvos
  diretorio_destino_padrao: string;
  // Formato padrão de saída (mp3, m4a, etc.)
  formato_padrao: FormatoSaida;
  // Template de nomenclatura do arquivo final (ex: "{indice} - {canal} - {titulo}")
  template_nome_arquivo: string;
  // Modo de nivelamento de áudio configurado
  modo_nivelamento: ModoNivelamento;
  // Valor alvo de sonoridade em LUFS (padrão: -14.0)
  valor_alvo_lufs: number;
  // Valor de ganho fixo em dB (padrão: 0.0)
  valor_ganho_db: number;
  // Indica se a imagem de capa deve ser embutida no arquivo
  embutir_capa: boolean;
  // Indica se as tags ID3 com metadados devem ser embutidas
  embutir_metadados: boolean;
  // Número de conexões concorrentes para download com aria2c por item
  numero_conexoes_aria2c: number;
  // Quantidade máxima de itens sendo baixados simultaneamente na fila (1 a 5, padrão: 1)
  downloads_simultaneos: number;
  // Quantidade máxima de conversões FFmpeg simultâneas (CPU). 0 = Automático (detectado por núcleos)
  conversoes_simultaneas: number;
}

// Payload do evento de progresso emitido pelo Tauri durante o processamento
export interface ProgressoDownload {
  // Identificador único do item sendo baixado/processado
  identificador_item: string;
  // Fase tipada atual do pipeline, usada para desenhar o stepper visual
  estagio: EstagioDownload;
  // Etapa textual atual ("Baixando", "Convertendo", "Nivelando", "Concluído", "Erro", "Cancelado")
  etapa_atual: string;
  // Percentual de conclusão GLOBAL do item (0.0 a 100.0), ponderado entre as fases
  percentual_concluido: number;
  // Percentual de conclusão apenas da fase atual (0.0 a 100.0)
  percentual_etapa: number;
  // Velocidade instantânea de download formatada (ex: "5.2 MiB/s")
  velocidade_download: string;
  // Mensagem explicativa em caso de erro
  mensagem_erro?: string | null;
}
