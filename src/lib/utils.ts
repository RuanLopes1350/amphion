// Utilitário padrão do shadcn/ui para mesclar classes Tailwind condicionalmente.

import { type ClassValue, clsx } from "clsx";
import { twMerge } from "tailwind-merge";

// Concatena e resolve conflitos de classes Tailwind CSS
export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}
