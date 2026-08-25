// Componente de Select padronizado. Força `appearance-none` porque o WebKitGTK (webview do Tauri
// no Linux) renderiza <select> com o widget nativo do GTK por padrão, ignorando cor de fundo/texto
// definidas via CSS — o que fazia o controle aparecer branco com texto cinza, ilegível sobre o tema
// escuro do app. Com appearance-none o elemento vira totalmente estilizável, e desenhamos a seta
// nós mesmos com um ícone lucide posicionado por cima.

import React from "react";
import { cn } from "../lib/utils";
import { ChevronDown } from "lucide-react";

export const Select = React.forwardRef<
  HTMLSelectElement,
  React.SelectHTMLAttributes<HTMLSelectElement>
>(({ className, children, ...props }, ref) => {
  return (
    <div className="relative">
      <select
        ref={ref}
        className={cn(
          "flex h-8 w-full appearance-none rounded-sm border border-slate-300 bg-slate-50 pl-2.5 pr-7 py-1 text-xs text-slate-900 transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-orange-600 focus-visible:border-orange-600 disabled:cursor-not-allowed disabled:opacity-50",
          className
        )}
        {...props}
      >
        {children}
      </select>
      <ChevronDown className="pointer-events-none absolute right-2 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-slate-500" />
    </div>
  );
});

Select.displayName = "Select";
