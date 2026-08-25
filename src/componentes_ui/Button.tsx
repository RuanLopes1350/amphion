// Componente de botão padronizado — instrumento de bancada: acento laranja único, borda fina,
// resposta tátil de "tecla pressionada" no active.

import React from "react";
import { cn } from "../lib/utils";

export interface PropriedadesBotao
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variante?: "padrao" | "secundario" | "destrutivo" | "contorno" | "fantasma" | "sucesso";
  tamanho?: "padrao" | "sm" | "lg" | "icone";
}

export const Button = React.forwardRef<HTMLButtonElement, PropriedadesBotao>(
  ({ className, variante = "padrao", tamanho = "padrao", ...props }, ref) => {
    const estilosBase =
      "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-sm text-[13px] font-medium transition-[background-color,color,transform] duration-100 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-orange-600 disabled:pointer-events-none disabled:opacity-40 cursor-pointer active:translate-y-px";

    const variantesEstilo = {
      padrao: "bg-orange-600 text-[#1a0f06] font-semibold hover:brightness-110 active:brightness-90",
      secundario: "bg-slate-200 text-slate-900 border border-slate-300 hover:bg-slate-300 active:bg-slate-300",
      destrutivo: "bg-red-600 text-[#1a0f06] font-semibold hover:brightness-110 active:brightness-90",
      contorno: "border border-slate-300 bg-transparent hover:bg-slate-200 text-slate-700",
      fantasma: "hover:bg-slate-200 text-slate-600 hover:text-slate-900",
      sucesso: "bg-emerald-600 text-[#0c1f0f] font-semibold hover:brightness-110 active:brightness-90",
    };

    const tamanhosEstilo = {
      padrao: "h-8 px-3 py-1.5",
      sm: "h-7 rounded-sm px-2.5 text-xs",
      lg: "h-9 rounded-sm px-6 text-sm",
      icone: "h-8 w-8",
    };

    return (
      <button
        ref={ref}
        className={cn(
          estilosBase,
          variantesEstilo[variante],
          tamanhosEstilo[tamanho],
          className
        )}
        {...props}
      />
    );
  }
);

Button.displayName = "Button";
