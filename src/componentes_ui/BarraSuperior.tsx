// Tira superior de chrome nativo da janela: apenas arraste e controles de minimizar/maximizar/fechar.
// Propositalmente isolada da navegação (abas/sidebar) — gerenciamento de janela é uma
// responsabilidade separada do resto da interface.

import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Minus, Square, Copy, X } from "lucide-react";
import iconeAmphion from "../assets/app-icon.png";

export const BarraSuperior: React.FC = () => {
  const [estaMaximizada, definirEstaMaximizada] = useState<boolean>(false);

  // Consulta o estado inicial da janela
  useEffect(() => {
    const verificarEstado = async () => {
      try {
        const maximizada = await invoke<boolean>("verificar_janela_maximizada");
        definirEstaMaximizada(maximizada);
      } catch {
        // Ignora caso executado fora do runtime Tauri
      }
    };
    verificarEstado();
  }, []);

  const lidarComMinimizar = async (e: React.MouseEvent) => {
    e.stopPropagation();
    try {
      await invoke("minimizar_janela");
    } catch (erro) {
      console.error("Erro ao minimizar janela:", erro);
    }
  };

  const lidarComAlternarMaximizar = async (e: React.MouseEvent) => {
    e.stopPropagation();
    try {
      const novoEstado = await invoke<boolean>("alternar_maximizar_janela");
      definirEstaMaximizada(novoEstado);
    } catch (erro) {
      console.error("Erro ao alternar maximização da janela:", erro);
    }
  };

  const lidarComFechar = async (e: React.MouseEvent) => {
    e.stopPropagation();
    try {
      await invoke("fechar_janela");
    } catch (erro) {
      console.error("Erro ao fechar janela:", erro);
    }
  };

  const lidarComMouseDown = async (e: React.MouseEvent) => {
    // Ignora botões do meio/direito e elementos interativos como botões e inputs
    if (e.button !== 0) return;
    const alvo = e.target as HTMLElement;
    if (alvo.closest("button") || alvo.closest("input") || alvo.closest("a")) {
      return;
    }

    try {
      await invoke("iniciar_arraste_janela");
    } catch (erro) {
      console.error("Erro ao iniciar arraste da janela:", erro);
    }
  };

  return (
    <header
      data-tauri-drag-region
      onMouseDown={lidarComMouseDown}
      onDoubleClick={lidarComAlternarMaximizar}
      className="flex items-center justify-between h-11 px-3 bg-slate-100 border-b border-slate-200 select-none shrink-0 z-50 text-slate-600 cursor-default"
    >
      <div data-tauri-drag-region className="flex items-center gap-2">
        <img
          src={iconeAmphion}
          alt="Amphion"
          className="h-12 w-12 object-contain select-none pointer-events-none"
        />
        <span className="font-mono text-[16px] font-semibold tracking-wide text-slate-500">
          AMPHION
        </span>
      </div>

      <div className="flex items-center h-full">
        <button
          type="button"
          onClick={lidarComMinimizar}
          className="h-8 w-10 flex items-center justify-center text-slate-500 hover:bg-slate-200 hover:text-slate-900 transition-colors cursor-pointer"
          title="Minimizar"
        >
          <Minus className="h-3.5 w-3.5" />
        </button>

        <button
          type="button"
          onClick={lidarComAlternarMaximizar}
          className="h-8 w-10 flex items-center justify-center text-slate-500 hover:bg-slate-200 hover:text-slate-900 transition-colors cursor-pointer"
          title={estaMaximizada ? "Restaurar Janela" : "Maximizar"}
        >
          {estaMaximizada ? (
            <Copy className="h-3 w-3 rotate-180" />
          ) : (
            <Square className="h-3 w-3" />
          )}
        </button>

        <button
          type="button"
          onClick={lidarComFechar}
          className="h-8 w-10 flex items-center justify-center text-slate-500 hover:bg-red-600 hover:text-white transition-colors cursor-pointer"
          title="Fechar"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>
    </header>
  );
};
