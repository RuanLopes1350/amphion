// Componente de Input padronizado no estilo shadcn/ui.

import React from "react";
import { cn } from "../lib/utils";

export const Input = React.forwardRef<
  HTMLInputElement,
  React.InputHTMLAttributes<HTMLInputElement>
>(({ className, type, ...props }, ref) => {
  return (
    <input
      type={type}
      className={cn(
        "flex h-8 w-full rounded-sm border border-slate-300 bg-slate-50 px-2.5 py-1 text-[13px] transition-colors file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-slate-500 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-orange-600 focus-visible:border-orange-600 disabled:cursor-not-allowed disabled:opacity-50 text-slate-900",
        className
      )}
      ref={ref}
      {...props}
    />
  );
});

Input.displayName = "Input";
