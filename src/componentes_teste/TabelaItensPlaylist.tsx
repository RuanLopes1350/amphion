// Componente da lista de faixas padronizado com componentes de Tabela do shadcn/ui.

import React from "react";
import { ItemMidia } from "../tipos/modelos_backend";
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
import { ListMusic, CheckSquare, Square, Trash2 } from "lucide-react";

interface PropriedadesTabelaItensPlaylist {
  itens: ItemMidia[];
  aoAlternarSelecaoItem: (indice: number) => void;
  aoSelecionarTodos: () => void;
  aoDesmarcarTodos: () => void;
  aoLimparLista: () => void;
  tituloPlaylist?: string | null;
}

const formatarDuracaoSegundos = (segundosTotais: number): string => {
  if (segundosTotais <= 0) return "--:--";

  const horas = Math.floor(segundosTotais / 3600);
  const minutos = Math.floor((segundosTotais % 3600) / 60);
  const segundos = segundosTotais % 60;

  const minutosTexto = minutos.toString().padStart(2, "0");
  const segundosTexto = segundos.toString().padStart(2, "0");

  if (horas > 0) {
    const horasTexto = horas.toString().padStart(2, "0");
    return `${horasTexto}:${minutosTexto}:${segundosTexto}`;
  }

  return `${minutosTexto}:${segundosTexto}`;
};

export const TabelaItensPlaylist: React.FC<PropriedadesTabelaItensPlaylist> = ({
  itens,
  aoAlternarSelecaoItem,
  aoSelecionarTodos,
  aoDesmarcarTodos,
  aoLimparLista,
  tituloPlaylist,
}) => {
  if (itens.length === 0) {
    return null;
  }

  const totalSelecionados = itens.filter((item) => item.selecionado_para_download).length;

  return (
    <Card className="mb-4">
      <CardHeader className="flex flex-row items-center justify-between pb-3">
        <div>
          <CardTitle className="text-sm font-semibold text-slate-900">
            <ListMusic className="h-4 w-4 text-orange-600" />
            Mídias Encontradas {tituloPlaylist ? `— ${tituloPlaylist}` : ""}
          </CardTitle>
          <div className="mt-1 flex items-center gap-2">
            <Badge variante="secundario" className="text-[11px] font-medium">
              {totalSelecionados} de {itens.length} selecionadas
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
            Marcar Todos
          </Button>
          <Button
            type="button"
            variante="secundario"
            tamanho="sm"
            onClick={aoDesmarcarTodos}
          >
            <Square className="h-3.5 w-3.5" />
            Desmarcar Todos
          </Button>
          <Button
            type="button"
            variante="fantasma"
            tamanho="sm"
            className="text-red-600 hover:bg-red-50 hover:text-red-700"
            onClick={aoLimparLista}
            title="Remove todos os itens desta lista (não afeta downloads já em andamento)"
          >
            <Trash2 className="h-3.5 w-3.5" />
            Limpar
          </Button>
        </div>
      </CardHeader>

      <CardContent className="p-0">
        <div className="max-h-[300px] overflow-y-auto border-t border-slate-200">
          <Table>
            <TableHeader>
              <TableRow className="bg-slate-50 hover:bg-slate-50">
                <TableHead className="w-12 text-center">Baixar</TableHead>
                <TableHead className="w-10 text-center">#</TableHead>
                <TableHead className="w-16">Capa</TableHead>
                <TableHead>Título</TableHead>
                <TableHead>Canal / Artista</TableHead>
                <TableHead className="w-20 text-right">Duração</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {itens.map((item, indice) => {
                const estaSelecionado = item.selecionado_para_download;
                const linhaPar = indice % 2 === 0;

                return (
                  <TableRow
                    key={item.identificador + "_" + indice}
                    className={`transition-opacity ${
                      !estaSelecionado ? "opacity-40 bg-slate-50" : linhaPar ? "bg-slate-100" : "bg-slate-50/50"
                    }`}
                  >
                    <TableCell className="text-center">
                      <input
                        type="checkbox"
                        checked={estaSelecionado}
                        onChange={() => aoAlternarSelecaoItem(indice)}
                        className="h-4 w-4 rounded-sm border-slate-300 text-orange-600 focus:ring-orange-600 cursor-pointer accent-orange-600"
                      />
                    </TableCell>
                    <TableCell className="text-center text-xs font-semibold text-slate-500">
                      {item.indice_na_playlist ?? indice + 1}
                    </TableCell>
                    <TableCell>
                      {item.url_miniatura ? (
                        <img
                          src={item.url_miniatura}
                          alt="Capa"
                          className="h-8 w-11 rounded-xs object-cover border border-slate-200"
                        />
                      ) : (
                        <span className="text-slate-400">—</span>
                      )}
                    </TableCell>
                    <TableCell className="font-medium text-slate-900">
                      {item.titulo_original}
                    </TableCell>
                    <TableCell className="text-slate-600">
                      {item.nome_canal}
                    </TableCell>
                    <TableCell className="text-right font-mono text-xs font-medium text-slate-600">
                      {formatarDuracaoSegundos(item.duracao_segundos)}
                    </TableCell>
                  </TableRow>
                );
              })}
            </TableBody>
          </Table>
        </div>
      </CardContent>
    </Card>
  );
};
