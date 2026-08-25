// Componente de controle de parâmetros e disparo de ações para o normalizador em lote no padrão shadcn/ui.

import React from "react";
import { ModoCalculoGanho, ParametrosNormalizacaoLote } from "../tipos/normalizacao";
import { Card, CardHeader, CardTitle, CardContent } from "../componentes_ui/Card";
import { Button } from "../componentes_ui/Button";
import { Select } from "../componentes_ui/Select";
import { Sliders, Activity, Sparkles, AlertTriangle, CheckCircle2, Square } from "lucide-react";

interface PropriedadesControleParametrosLote {
  parametros: ParametrosNormalizacaoLote;
  aoAlterarParametros: (novosParametros: ParametrosNormalizacaoLote) => void;
  aoDispararPasso1: () => void;
  aoDispararPasso2: () => void;
  aoCancelarExecucao: () => void;
  emAnalise: boolean;
  emNormalizacao: boolean;
  possuiItensAnalisados: boolean;
  totalSelecionados: number;
}

export const ControleParametrosLote: React.FC<PropriedadesControleParametrosLote> = ({
  parametros,
  aoAlterarParametros,
  aoDispararPasso1,
  aoDispararPasso2,
  aoCancelarExecucao,
  emAnalise,
  emNormalizacao,
  possuiItensAnalisados,
  totalSelecionados,
}) => {
  const emExecucao = emAnalise || emNormalizacao;

  return (
    <Card className="mb-3">
      <CardHeader className="pb-3">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
          <CardTitle className="text-sm font-semibold text-slate-900">
            <Sliders className="h-4 w-4 text-orange-600" />
            Parâmetros Acústicos e Ações de Lote
          </CardTitle>

          <div className="flex flex-wrap items-center gap-2">
            {/* Botão de Cancelamento Imediato quando houver execução */}
            {emExecucao && (
              <Button
                type="button"
                variante="destrutivo"
                onClick={aoCancelarExecucao}
              >
                <Square className="h-4 w-4" />
                Cancelar Execução
              </Button>
            )}

            {/* Botão Passo 1: Medição Rápida */}
            {!emExecucao && (
              <Button
                type="button"
                variante="padrao"
                onClick={aoDispararPasso1}
                disabled={totalSelecionados === 0}
              >
                <Activity className="h-4 w-4" />
                Passo 1: Medir Volumes ({totalSelecionados})
              </Button>
            )}

            {/* Botão Passo 2: Aplicação do Ganho */}
            {!emExecucao && (
              <Button
                type="button"
                variante="sucesso"
                onClick={aoDispararPasso2}
                disabled={!possuiItensAnalisados || totalSelecionados === 0}
              >
                <Sparkles className="h-4 w-4" />
                Passo 2: Aplicar Ganho
              </Button>
            )}
          </div>
        </div>
      </CardHeader>

      <CardContent className="space-y-4">
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          {/* Slider 1: Volume Alvo (LUFS) */}
          <div className="space-y-1.5 bg-slate-50 p-3 rounded-sm border border-slate-200">
            <div className="flex justify-between items-center text-xs font-semibold text-slate-700">
              <span>Volume Alvo (LUFS):</span>
              <span className="font-mono text-sm font-bold text-orange-600">
                {parametros.volume_alvo_lufs.toFixed(1)} LUFS
              </span>
            </div>
            <input
              type="range"
              min="-24.0"
              max="-9.0"
              step="0.5"
              value={parametros.volume_alvo_lufs}
              onChange={(e) =>
                aoAlterarParametros({
                  ...parametros,
                  volume_alvo_lufs: parseFloat(e.target.value),
                })
              }
              className="w-full h-1.5 bg-slate-300 rounded-sm appearance-none cursor-pointer accent-orange-600"
              disabled={emExecucao}
            />
            <div className="flex justify-between text-[10px] text-slate-500">
              <span>-24.0 (Dinâmico)</span>
              <span className="font-semibold text-orange-600">-14.0 (Streaming)</span>
              <span>-9.0 (Alto)</span>
            </div>
          </div>

          {/* Slider 2: Pico Máximo (dBTP) */}
          <div className="space-y-1.5 bg-slate-50 p-3 rounded-sm border border-slate-200">
            <div className="flex justify-between items-center text-xs font-semibold text-slate-700">
              <span>Teto Máximo (True Peak):</span>
              <span className="font-mono text-sm font-bold text-slate-800">
                {parametros.pico_maximo_dbtp.toFixed(1)} dBTP
              </span>
            </div>
            <input
              type="range"
              min="-3.0"
              max="0.0"
              step="0.1"
              value={parametros.pico_maximo_dbtp}
              onChange={(e) =>
                aoAlterarParametros({
                  ...parametros,
                  pico_maximo_dbtp: parseFloat(e.target.value),
                })
              }
              className="w-full h-1.5 bg-slate-300 rounded-sm appearance-none cursor-pointer accent-orange-600"
              disabled={emExecucao}
            />
            <div className="flex justify-between text-[10px] text-slate-500">
              <span>-3.0 dBTP</span>
              <span className="font-semibold text-slate-700">-1.5 dBTP (Seguro)</span>
              <span>0.0 dBTP</span>
            </div>
          </div>

          {/* Seletor de Modo: Faixa vs Álbum */}
          <div className="space-y-1.5 bg-slate-50 p-3 rounded-sm border border-slate-200">
            <label className="text-xs font-semibold text-slate-700 block">
              Modo de Equalização:
            </label>
            <Select
              value={parametros.modo_calculo}
              onChange={(e) =>
                aoAlterarParametros({
                  ...parametros,
                  modo_calculo: e.target.value as ModoCalculoGanho,
                })
              }
              disabled={emExecucao}
            >
              <option value="ModoFaixa">Modo Faixa (Individual — Mesmo Volume)</option>
              <option value="ModoAlbum">Modo Álbum (Homogêneo — Preserva Dinâmica)</option>
            </Select>
            <span className="text-[10px] text-slate-500 block leading-tight">
              {parametros.modo_calculo === "ModoFaixa"
                ? "Cada música atinge exatamente o volume alvo selecionado."
                : "Aplica o mesmo ganho em todas as faixas pela média do lote."}
            </span>
          </div>
        </div>

        {/* Opção de Saída e Sobrescrita Segura */}
        <div className="flex flex-wrap items-center justify-between gap-3 pt-2 border-t border-slate-100 text-xs">
          <label className="flex items-center gap-2 font-medium text-slate-700 cursor-pointer">
            <input
              type="checkbox"
              checked={parametros.sobrescrever_originais}
              onChange={(e) =>
                aoAlterarParametros({
                  ...parametros,
                  sobrescrever_originais: e.target.checked,
                })
              }
              disabled={emExecucao}
              className="h-4 w-4 rounded-sm border-slate-300 text-orange-600 focus:ring-orange-600 cursor-pointer accent-orange-600"
            />
            <span>Sobrescrever os arquivos originais após concluir</span>
          </label>

          {parametros.sobrescrever_originais ? (
            <span className="flex items-center gap-1.5 rounded-sm border border-amber-200 bg-amber-50 px-2 py-1 text-[11px] font-medium normal-case text-amber-700">
              <AlertTriangle className="h-3 w-3 shrink-0" />
              Os arquivos originais serão substituídos permanentemente.
            </span>
          ) : (
            <span className="flex items-center gap-1.5 rounded-sm border border-emerald-200 bg-emerald-50 px-2 py-1 text-[11px] font-medium normal-case text-emerald-700">
              <CheckCircle2 className="h-3 w-3 shrink-0" />
              Os arquivos serão salvos na subpasta &quot;_Normalizadas&quot; preservando os originais.
            </span>
          )}
        </div>
      </CardContent>
    </Card>
  );
};
