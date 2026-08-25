// Componente de tabela com métricas de diagnóstico acústico e status por faixa no padrão shadcn/ui.

import React from "react";
import { ItemAudioLote, StatusFaixaLote } from "../tipos/normalizacao";
import { Card, CardHeader, CardTitle, CardContent } from "../componentes_ui/Card";
import { Button } from "../componentes_ui/Button";
import { Badge } from "../componentes_ui/Badge";
import {
  Table,
  TableHeader,
  TableBody,
  TableRow,
  TableHead,
  TableCell,
} from "../componentes_ui/Table";
import {
  FileAudio,
  CheckSquare,
  Square,
  AlertTriangle,
  CheckCircle2,
  Loader2,
  Clock,
} from "lucide-react";

interface PropriedadesTabelaDiagnosticoAudio {
  itens: ItemAudioLote[];
  aoAlternarSelecaoItem: (indice: number) => void;
  aoSelecionarTodos: () => void;
  aoDesmarcarTodos: () => void;
}

// Formata bytes para string legível (ex: "7.4 MB")
const formatarTamanhoBytes = (bytes: number): string => {
  if (bytes <= 0) return "0 B";
  const megabytes = bytes / (1024 * 1024);
  return `${megabytes.toFixed(1)} MB`;
};

// Renderiza o badge de status apropriado para a faixa
const renderizarStatusFaixa = (status: StatusFaixaLote) => {
  if (status === "Pendente") {
    return (
      <Badge variante="secundario" className="gap-1 text-[11px]">
        <Clock className="h-3 w-3 text-slate-500" />
        Pendente
      </Badge>
    );
  }

  if (status === "Analisando") {
    return (
      <Badge variante="padrao" className="gap-1 text-[11px] bg-orange-50 text-orange-600 border-orange-200">
        <Loader2 className="h-3 w-3 animate-spin text-orange-600" />
        Medindo...
      </Badge>
    );
  }

  if (status === "Analisado") {
    return (
      <Badge variante="contorno" className="gap-1 text-[11px] text-slate-700 font-medium">
        ✓ Medido
      </Badge>
    );
  }

  if (status === "Normalizando") {
    return (
      <Badge variante="sucesso" className="gap-1 text-[11px] bg-emerald-50 text-emerald-700 border-emerald-200">
        <Loader2 className="h-3 w-3 animate-spin text-emerald-600" />
        Gravando...
      </Badge>
    );
  }

  if (status === "Concluido") {
    return (
      <Badge variante="sucesso" className="gap-1 text-[11px]">
        <CheckCircle2 className="h-3 w-3" />
        Pronto
      </Badge>
    );
  }

  if (typeof status === "object" && "Falha" in status) {
    return (
      <Badge variante="destrutivo" className="gap-1 text-[11px]" title={status.Falha}>
        <AlertTriangle className="h-3 w-3" />
        Erro
      </Badge>
    );
  }

  return null;
};

interface PropriedadesLinhaTabelaDiagnosticoAudio {
  item: ItemAudioLote;
  indice: number;
  aoAlternarSelecaoItem: (indice: number) => void;
}

// Componente memoizado para renderizar cada linha individual da tabela com alta performance.
// Só re-renderiza quando o item específico tem seu status, seleção ou métricas alterados.
const LinhaTabelaDiagnosticoAudio = React.memo<PropriedadesLinhaTabelaDiagnosticoAudio>(
  ({ item, indice, aoAlternarSelecaoItem }) => {
    const linhaPar = indice % 2 === 0;
    const temMetricas = item.metricas != null;
    const ganho = item.ganho_calculado_db;

    return (
      <TableRow
        className={`transition-opacity text-xs ${
          !item.selecionado
            ? "opacity-40 bg-slate-50"
            : linhaPar
            ? "bg-slate-100"
            : "bg-slate-50/50"
        }`}
      >
        <TableCell className="text-center">
          <input
            type="checkbox"
            checked={item.selecionado}
            onChange={() => aoAlternarSelecaoItem(indice)}
            className="h-4 w-4 rounded-sm border-slate-300 text-orange-600 focus:ring-orange-600 cursor-pointer accent-orange-600"
          />
        </TableCell>

        <TableCell className="text-center font-semibold text-slate-500">
          {indice + 1}
        </TableCell>

        <TableCell className="font-medium text-slate-900 max-w-[200px] truncate" title={item.caminho_absoluto}>
          {item.nome_arquivo}
        </TableCell>

        <TableCell className="text-right font-mono text-slate-600">
          {formatarTamanhoBytes(item.tamanho_bytes)}
        </TableCell>

        <TableCell className="text-center font-mono">
          {temMetricas && item.metricas ? (
            <span className="font-semibold text-slate-800">
              {item.metricas.volume_integrado_lufs.toFixed(1)} LUFS
            </span>
          ) : (
            <span className="text-slate-400">—</span>
          )}
        </TableCell>

        <TableCell className="text-center font-mono">
          {temMetricas && item.metricas ? (
            <span className="text-slate-700">
              {item.metricas.pico_real_dbtp.toFixed(1)} dBTP
            </span>
          ) : (
            <span className="text-slate-400">—</span>
          )}
        </TableCell>

        <TableCell className="text-center font-mono text-slate-600">
          {temMetricas && item.metricas ? (
            `${item.metricas.faixa_dinamica_lra.toFixed(1)} LRA`
          ) : (
            <span className="text-slate-400">—</span>
          )}
        </TableCell>

        {/* Ganho Previsto com destaque visual */}
        <TableCell className="text-center font-mono font-bold">
          {ganho != null ? (
            <span
              className={
                ganho > 0
                  ? "text-emerald-700 bg-emerald-50 px-1.5 py-0.5 rounded border border-emerald-200"
                  : ganho < 0
                  ? "text-amber-700 bg-amber-50 px-1.5 py-0.5 rounded border border-amber-200"
                  : "text-slate-700"
              }
            >
              {ganho > 0 ? `+${ganho.toFixed(1)} dB` : `${ganho.toFixed(1)} dB`}
            </span>
          ) : (
            <span className="text-slate-400">—</span>
          )}
        </TableCell>

        {/* Risco de Clipping */}
        <TableCell className="text-center">
          {temMetricas ? (
            item.risco_clipping ? (
              <Badge variante="destrutivo" className="text-[10px] px-1.5 py-0" title="Pico ultrapassará o limite seguro (-0.5 dBTP)">
                ⚠️ Clipping
              </Badge>
            ) : (
              <span className="text-emerald-700 font-semibold text-[11px]">✓ Seguro</span>
            )
          ) : (
            <span className="text-slate-400">—</span>
          )}
        </TableCell>

        <TableCell className="text-center">
          {renderizarStatusFaixa(item.status)}
        </TableCell>
      </TableRow>
    );
  },
  (anterior, proximo) =>
    anterior.item === proximo.item &&
    anterior.indice === proximo.indice
);

export const TabelaDiagnosticoAudio: React.FC<PropriedadesTabelaDiagnosticoAudio> = ({
  itens,
  aoAlternarSelecaoItem,
  aoSelecionarTodos,
  aoDesmarcarTodos,
}) => {
  const totalSelecionados = React.useMemo(
    () => itens.filter((i) => i.selecionado).length,
    [itens]
  );

  if (itens.length === 0) {
    return (
      <Card className="text-center py-12 px-4 border-dashed border-2 border-slate-200">
        <div className="flex flex-col items-center justify-center space-y-2">
          <div className="h-10 w-10 rounded-full bg-slate-100 flex items-center justify-center text-slate-400">
            <FileAudio className="h-5 w-5" />
          </div>
          <h3 className="font-semibold text-slate-800 text-sm">Nenhum arquivo carregado</h3>
          <p className="text-xs text-slate-500 max-w-sm">
            Clique em <strong>&quot;Selecionar Pasta&quot;</strong> ou <strong>&quot;Selecionar Arquivos&quot;</strong> acima para carregar suas músicas locais e iniciar a medição acústica.
          </p>
        </div>
      </Card>
    );
  }

  return (
    <Card className="mb-4">
      <CardHeader className="flex flex-row items-center justify-between pb-3">
        <div>
          <CardTitle className="text-sm font-semibold text-slate-900">
            <FileAudio className="h-4 w-4 text-orange-600" />
            Diagnóstico e Métricas das Faixas
          </CardTitle>
          <div className="mt-1 flex items-center gap-2">
            <Badge variante="secundario" className="text-[11px] font-medium">
              {totalSelecionados} de {itens.length} faixas selecionadas
            </Badge>
          </div>
        </div>

        <div className="flex gap-2">
          <Button
            type="button"
            variante="secundario"
            tamanho="sm"
            onClick={aoSelecionarTodos}
          >
            <CheckSquare className="h-3.5 w-3.5" />
            Marcar Todas
          </Button>
          <Button
            type="button"
            variante="secundario"
            tamanho="sm"
            onClick={aoDesmarcarTodos}
          >
            <Square className="h-3.5 w-3.5" />
            Desmarcar Todas
          </Button>
        </div>
      </CardHeader>

      <CardContent className="p-0">
        <div className="max-h-[380px] overflow-y-auto border-t border-slate-200">
          <Table>
            <TableHeader>
              <TableRow className="bg-slate-50 hover:bg-slate-50 text-xs">
                <TableHead className="w-10 text-center">Sel.</TableHead>
                <TableHead className="w-8 text-center">#</TableHead>
                <TableHead>Arquivo</TableHead>
                <TableHead className="w-20 text-right">Tamanho</TableHead>
                <TableHead className="w-28 text-center">Volume Atual</TableHead>
                <TableHead className="w-24 text-center">Pico Real</TableHead>
                <TableHead className="w-20 text-center">Dinâmica</TableHead>
                <TableHead className="w-28 text-center">Ganho Previsto</TableHead>
                <TableHead className="w-24 text-center">Distorção</TableHead>
                <TableHead className="w-28 text-center">Status</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {itens.map((item, indice) => (
                <LinhaTabelaDiagnosticoAudio
                  key={item.identificador}
                  item={item}
                  indice={indice}
                  aoAlternarSelecaoItem={aoAlternarSelecaoItem}
                />
              ))}
            </TableBody>
          </Table>
        </div>
      </CardContent>
    </Card>
  );
};
