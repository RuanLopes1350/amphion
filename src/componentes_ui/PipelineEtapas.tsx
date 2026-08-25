// Componente de stepper visual que representa as fases reais do pipeline de processamento
// de um item (baixando → convertendo → finalizando → concluído), no padrão shadcn/ui do projeto.

import React from "react";
import { cn } from "../lib/utils";
import { EstagioDownload } from "../tipos/modelos_backend";
import { DownloadCloud, AudioLines, PackageCheck, CheckCircle2, AlertTriangle, Ban, Loader2 } from "lucide-react";

export interface PropriedadesPipelineEtapas {
  estagio: EstagioDownload;
  percentualEtapa: number;
  className?: string;
}

type StatusNo = "pendente" | "ativo" | "concluido" | "erro" | "cancelado";

interface DefinicaoEtapa {
  chave: EstagioDownload;
  rotulo: string;
  Icone: React.ComponentType<{ className?: string }>;
}

// As 3 fases reais de trabalho do pipeline. "Conectando" é tratado como parte inicial de
// "Baixando" para não poluir o stepper com uma fase quase instantânea.
const ETAPAS: DefinicaoEtapa[] = [
  { chave: "baixando", rotulo: "Baixando", Icone: DownloadCloud },
  { chave: "convertendo", rotulo: "Convertendo", Icone: AudioLines },
  { chave: "finalizando", rotulo: "Finalizando", Icone: PackageCheck },
];

// Determina em que índice de ETAPAS o estágio atual do backend se encaixa (0, 1 ou 2).
function indiceDaEtapaAtual(estagio: EstagioDownload): number {
  if (estagio === "na_fila" || estagio === "conectando" || estagio === "baixando") return 0;
  if (estagio === "convertendo") return 1;
  if (estagio === "finalizando" || estagio === "concluido") return 2;
  return -1;
}

function statusDoNo(indiceNo: number, indiceAtual: number, estagio: EstagioDownload): StatusNo {
  if (estagio === "erro") {
    return indiceNo < indiceAtual ? "concluido" : indiceNo === indiceAtual ? "erro" : "pendente";
  }
  if (estagio === "cancelado") {
    return indiceNo <= indiceAtual ? "cancelado" : "pendente";
  }
  if (estagio === "concluido") {
    return "concluido";
  }
  if (indiceNo < indiceAtual) return "concluido";
  if (indiceNo === indiceAtual) return "ativo";
  return "pendente";
}

const ESTILOS_NO: Record<StatusNo, string> = {
  pendente: "border-slate-300 bg-slate-100 text-slate-400",
  ativo: "border-orange-600 bg-orange-50 text-orange-600",
  concluido: "border-emerald-600 bg-emerald-600 text-white",
  erro: "border-red-600 bg-red-50 text-red-700",
  cancelado: "border-slate-300 bg-slate-100 text-slate-400",
};

const ESTILOS_LINHA: Record<StatusNo, string> = {
  pendente: "bg-slate-200",
  ativo: "bg-slate-200",
  concluido: "bg-emerald-600",
  erro: "bg-slate-200",
  cancelado: "bg-slate-200",
};

export const PipelineEtapas: React.FC<PropriedadesPipelineEtapas> = ({
  estagio,
  percentualEtapa,
  className,
}) => {
  const indiceAtual = indiceDaEtapaAtual(estagio);

  return (
    <div className={cn("flex items-center", className)}>
      {ETAPAS.map((etapa, indice) => {
        const status = statusDoNo(indice, indiceAtual, estagio);
        const ehUltimo = indice === ETAPAS.length - 1;
        const Icone = etapa.Icone;

        return (
          <React.Fragment key={etapa.chave}>
            <div className="flex flex-col items-center gap-1" title={`${etapa.rotulo}${status === "ativo" ? ` — ${Math.round(percentualEtapa)}%` : ""}`}>
              <div
                className={cn(
                  "flex h-6 w-6 shrink-0 items-center justify-center rounded-full border-2 transition-colors",
                  ESTILOS_NO[status]
                )}
              >
                {status === "ativo" && <Loader2 className="h-3.5 w-3.5 animate-spin" />}
                {status === "concluido" && <CheckCircle2 className="h-3.5 w-3.5" />}
                {status === "erro" && <AlertTriangle className="h-3.5 w-3.5" />}
                {status === "cancelado" && <Ban className="h-3 w-3" />}
                {status === "pendente" && <Icone className="h-3 w-3" />}
              </div>
              <span
                className={cn(
                  "font-mono text-[9px] font-semibold uppercase tracking-wide leading-none",
                  status === "ativo"
                    ? "text-orange-600"
                    : status === "concluido"
                    ? "text-emerald-600"
                    : status === "erro"
                    ? "text-red-600"
                    : "text-slate-400"
                )}
              >
                {etapa.rotulo}
              </span>
            </div>

            {!ehUltimo && (
              <div className={cn("mx-1.5 mb-4 h-0.5 flex-1 rounded-full transition-colors", ESTILOS_LINHA[status])} />
            )}
          </React.Fragment>
        );
      })}
    </div>
  );
};
