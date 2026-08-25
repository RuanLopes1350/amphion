// Tipos TypeScript para o Normalizador de Volume em Lote Independente do Amphion.
// Espelha fielmente as estruturas e enums do backend Rust.

export type StatusFaixaLote =
  | "Pendente"
  | "Analisando"
  | "Analisado"
  | "Normalizando"
  | "Concluido"
  | { Falha: string };

export type ModoCalculoGanho = "ModoFaixa" | "ModoAlbum";

export interface MetricasAcusticas {
  volume_integrado_lufs: number;
  pico_real_dbtp: number;
  faixa_dinamica_lra: number;
  limiar_silencio: number;
}

export interface ItemAudioLote {
  identificador: string;
  caminho_absoluto: string;
  nome_arquivo: string;
  tamanho_bytes: number;
  duracao_segundos: number;
  metricas?: MetricasAcusticas | null;
  ganho_calculado_db?: number | null;
  risco_clipping: boolean;
  selecionado: boolean;
  status: StatusFaixaLote;
}

export interface ParametrosNormalizacaoLote {
  volume_alvo_lufs: number;
  pico_maximo_dbtp: number;
  modo_calculo: ModoCalculoGanho;
  sobrescrever_originais: boolean;
  pasta_destino_personalizada?: string | null;
  limite_threads_paralelas: number;
}

export interface EventoProgressoLote {
  identificador_item: string;
  status: StatusFaixaLote;
  percentual: number;
  mensagem?: string | null;
  metricas?: MetricasAcusticas | null;
  ganho_calculado_db?: number | null;
  risco_clipping?: boolean | null;
}

export interface ResumoProcessamentoLote {
  total_itens: number;
  itens_sucesso: number;
  itens_falha: number;
  tempo_total_segundos: number;
}
