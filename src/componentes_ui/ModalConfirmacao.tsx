// Modal de confirmação reutilizável, substituindo window.confirm() nativo do navegador.
// Usa <dialog> nativo: foco preso automaticamente, ESC fecha, backdrop real via ::backdrop —
// sem reinventar affordance de modal na mão.

import React, { useEffect, useRef } from "react";
import { AlertTriangle, HelpCircle } from "lucide-react";
import { Button } from "./Button";

export interface PropriedadesModalConfirmacao {
  aberto: boolean;
  titulo: string;
  descricao: string;
  textoConfirmar?: string;
  textoCancelar?: string;
  variante?: "destrutivo" | "padrao";
  aoConfirmar: () => void;
  aoFechar: () => void;
}

export const ModalConfirmacao: React.FC<PropriedadesModalConfirmacao> = ({
  aberto,
  titulo,
  descricao,
  textoConfirmar = "Confirmar",
  textoCancelar = "Cancelar",
  variante = "padrao",
  aoConfirmar,
  aoFechar,
}) => {
  const refDialog = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const dialog = refDialog.current;
    if (!dialog) return;

    if (aberto && !dialog.open) {
      dialog.showModal();
    } else if (!aberto && dialog.open) {
      dialog.close();
    }
  }, [aberto]);

  const Icone = variante === "destrutivo" ? AlertTriangle : HelpCircle;

  return (
    <dialog
      ref={refDialog}
      onCancel={aoFechar}
      onClick={(e) => {
        // Fecha ao clicar no backdrop (fora do painel interno)
        if (e.target === refDialog.current) aoFechar();
      }}
      className="m-auto w-[380px] rounded-sm border border-slate-300 bg-slate-100 p-0 text-slate-900 shadow-[0_8px_24px_rgba(0,0,0,0.45)] backdrop:bg-black/60"
    >
      <div className="flex items-start gap-3 p-4">
        <div
          className={`flex h-8 w-8 shrink-0 items-center justify-center rounded-sm ${
            variante === "destrutivo"
              ? "bg-red-50 text-red-600"
              : "bg-orange-50 text-orange-600"
          }`}
        >
          <Icone className="h-4 w-4" />
        </div>
        <div className="flex-1 pt-0.5">
          <h2 className="text-[13px] font-semibold text-slate-900">{titulo}</h2>
          <p className="mt-1 text-[12px] leading-relaxed text-slate-600">{descricao}</p>
        </div>
      </div>

      <div className="flex justify-end gap-2 border-t border-slate-200 p-3">
        <Button type="button" variante="secundario" tamanho="sm" onClick={aoFechar}>
          {textoCancelar}
        </Button>
        <Button
          type="button"
          variante={variante === "destrutivo" ? "destrutivo" : "padrao"}
          tamanho="sm"
          onClick={() => {
            aoConfirmar();
            aoFechar();
          }}
        >
          {textoConfirmar}
        </Button>
      </div>
    </dialog>
  );
};
