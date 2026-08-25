// Componente de barra de progresso no padrão shadcn/ui.

import React from "react";
import { cn } from "../lib/utils";

export interface PropriedadesProgresso
  extends React.HTMLAttributes<HTMLDivElement> {
  valor?: number;
  variante?: "padrao" | "sucesso" | "erro" | "aviso";
}

export const Progress = React.forwardRef<HTMLDivElement, PropriedadesProgresso>(
  ({ className, valor = 0, variante = "padrao", ...props }, ref) => {
    const variantesCor = {
      padrao: "bg-orange-600",
      sucesso: "bg-emerald-600",
      erro: "bg-red-600",
      aviso: "bg-amber-500",
    };

    const valorAparado = Math.min(Math.max(valor, 0), 100);

    return (
      <div
        ref={ref}
        className={cn(
          "relative h-1.5 w-full overflow-hidden rounded-sm bg-slate-50",
          className
        )}
        {...props}
      >
        <div
          className={cn(
            "h-full w-full flex-1 transition-all duration-300 ease-in-out",
            variantesCor[variante]
          )}
          style={{ transform: `translateX(-${100 - valorAparado}%)` }}
        />
      </div>
    );
  }
);

Progress.displayName = "Progress";
