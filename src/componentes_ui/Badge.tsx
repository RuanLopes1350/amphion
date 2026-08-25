// Componente de Badge — etiqueta gravada de instrumento: mono, maiúsculas, tracking, radius mínimo.

import React from "react";
import { cn } from "../lib/utils";

export interface PropriedadesBadge
  extends React.HTMLAttributes<HTMLDivElement> {
  variante?: "padrao" | "secundario" | "destrutivo" | "contorno" | "sucesso" | "aviso";
}

export function Badge({
  className,
  variante = "padrao",
  ...props
}: PropriedadesBadge) {
  const variantes = {
    padrao: "border-transparent bg-orange-600 text-[#1a0f06]",
    secundario: "border-transparent bg-slate-200 text-slate-700",
    destrutivo: "border-red-200 bg-red-50 text-red-700",
    contorno: "text-slate-600 border-slate-300",
    sucesso: "border-emerald-200 bg-emerald-50 text-emerald-700",
    aviso: "border-amber-200 bg-amber-50 text-amber-700",
  };

  return (
    <div
      className={cn(
        "inline-flex items-center rounded-sm border px-1.5 py-0.5 font-mono text-[10px] font-semibold uppercase tracking-wide transition-colors focus:outline-none focus:ring-2 focus:ring-ring focus:ring-offset-2",
        variantes[variante],
        className
      )}
      {...props}
    />
  );
}
