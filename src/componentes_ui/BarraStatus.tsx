// Barra de status inferior — leitura agregada e ao vivo da fila de downloads, no espírito de
// uma barra de status de ferramenta nativa (VS Code, JetBrains). Assina os mesmos eventos do
// backend de forma independente, sem depender de qual aba está ativa no momento.

import React, { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { ProgressoDownload, EstagioDownload } from "../tipos/modelos_backend";
import { DownloadCloud, AudioLines, CheckCircle2 } from "lucide-react";

export const BarraStatus: React.FC = () => {
  const [estagios, definirEstagios] = useState<Record<string, EstagioDownload>>({});

  useEffect(() => {
    let desinscrever: (() => void) | null = null;
    let cancelado = false;

    const configurarEscuta = async () => {
      try {
        const unlisten = await listen<ProgressoDownload>("progresso-item", (evento) => {
          const dados = evento.payload;
          definirEstagios((anterior) => ({
            ...anterior,
            [dados.identificador_item]: dados.estagio,
          }));
        });

        if (cancelado) {
          unlisten();
        } else {
          desinscrever = unlisten;
        }
      } catch (erro) {
        console.error("Falha ao registrar listener de status global:", erro);
      }
    };

    configurarEscuta();

    return () => {
      cancelado = true;
      if (desinscrever) desinscrever();
    };
  }, []);

  const valores = Object.values(estagios);
  const baixando = valores.filter((e) => e === "baixando" || e === "conectando").length;
  const convertendo = valores.filter((e) => e === "convertendo" || e === "finalizando").length;
  const concluidos = valores.filter((e) => e === "concluido").length;
  const ativo = baixando > 0 || convertendo > 0;

  return (
    <footer className="flex h-6 shrink-0 items-center justify-between border-t border-slate-200 bg-slate-100 px-3 font-mono text-[10px] text-slate-500 select-none">
      <div className="flex items-center gap-3">
        <span className={ativo ? "text-orange-600 font-semibold" : ""}>
          {ativo ? "PROCESSANDO" : "OCIOSO"}
        </span>
        {baixando > 0 && (
          <span className="flex items-center gap-1 text-slate-600">
            <DownloadCloud className="h-3 w-3" />
            {baixando}
          </span>
        )}
        {convertendo > 0 && (
          <span className="flex items-center gap-1 text-slate-600">
            <AudioLines className="h-3 w-3" />
            {convertendo}
          </span>
        )}
        {concluidos > 0 && (
          <span className="flex items-center gap-1 text-slate-600">
            <CheckCircle2 className="h-3 w-3" />
            {concluidos}
          </span>
        )}
      </div>
      <div className="text-slate-500">Amphion</div>
    </footer>
  );
};
