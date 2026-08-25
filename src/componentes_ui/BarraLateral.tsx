// Barra lateral de navegação principal — substitui as antigas abas horizontais.
// Lista vertical densa de destinos, no espírito de um rail de ferramenta nativa (não abas de navegador).

import React from "react";
import { cn } from "../lib/utils";
import { Download, Settings, AudioWaveform } from "lucide-react";

export type AbaNavegacao = "downloads" | "normalizador" | "configuracoes";

interface PropriedadesBarraLateral {
  abaAtiva: AbaNavegacao;
  aoMudarAba: (novaAba: AbaNavegacao) => void;
  totalItensDownload?: number;
}

interface DefinicaoDestino {
  chave: AbaNavegacao;
  rotulo: string;
  Icone: React.ComponentType<{ className?: string }>;
}

const DESTINOS: DefinicaoDestino[] = [
  { chave: "downloads", rotulo: "Downloads", Icone: Download },
  { chave: "normalizador", rotulo: "Normalizador", Icone: AudioWaveform },
  { chave: "configuracoes", rotulo: "Configurações", Icone: Settings },
];

export const BarraLateral: React.FC<PropriedadesBarraLateral> = ({
  abaAtiva,
  aoMudarAba,
  totalItensDownload = 0,
}) => {
  return (
    <nav className="flex w-44 shrink-0 flex-col bg-slate-100 border-r border-slate-200 py-2">
      <div className="flex flex-col gap-0.5 px-2">
        {DESTINOS.map((destino) => {
          const ativo = abaAtiva === destino.chave;
          const Icone = destino.Icone;

          return (
            <button
              key={destino.chave}
              type="button"
              onClick={() => aoMudarAba(destino.chave)}
              className={cn(
                "flex items-center gap-2.5 rounded-sm px-2.5 py-2 text-left text-[13px] font-medium transition-colors cursor-pointer",
                ativo
                  ? "bg-slate-200 text-orange-600"
                  : "text-slate-600 hover:bg-slate-200/60 hover:text-slate-900"
              )}
            >
              <Icone className={cn("h-4 w-4 shrink-0", ativo ? "text-orange-600" : "text-slate-500")} />
              <span className="flex-1 truncate">{destino.rotulo}</span>
              {destino.chave === "downloads" && totalItensDownload > 0 && (
                <span
                  className={cn(
                    "font-mono text-[10px] font-bold px-1.5 py-0.5 rounded-sm",
                    ativo ? "bg-orange-600 text-[#1a0f06]" : "bg-slate-300 text-slate-700"
                  )}
                >
                  {totalItensDownload}
                </span>
              )}
            </button>
          );
        })}
      </div>

      <div className="mt-auto px-3 py-2">
        <span className="font-mono text-[10px] text-slate-500 tracking-wide">v0.1.0</span>
      </div>
    </nav>
  );
};
