// Componente de entrada e análise de URL padronizado com shadcn/ui e ícones Lucide.

import React, { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { InformacaoLink } from "../tipos/modelos_backend";
import { Card, CardHeader, CardTitle, CardDescription, CardContent } from "../componentes_ui/Card";
import { Input } from "../componentes_ui/Input";
import { Button } from "../componentes_ui/Button";
import { Search, Loader2, AlertCircle } from "lucide-react";

interface PropriedadesPainelEntradaUrl {
  aoConcluirAnalise: (informacao: InformacaoLink) => void;
  estaCarregando: boolean;
  definirEstaCarregando: (carregando: boolean) => void;
}

export const PainelEntradaUrl: React.FC<PropriedadesPainelEntradaUrl> = ({
  aoConcluirAnalise,
  estaCarregando,
  definirEstaCarregando,
}) => {
  const [urlDigitada, definirUrlDigitada] = useState<string>("");
  const [mensagemErro, definirMensagemErro] = useState<string | null>(null);

  const lidarComAnalise = async () => {
    const urlLimpa = urlDigitada.trim();

    if (!urlLimpa) {
      definirMensagemErro("Por favor, cole um link válido do YouTube ou YouTube Music.");
      return;
    }

    definirMensagemErro(null);
    definirEstaCarregando(true);

    try {
      const resultado = await invoke<InformacaoLink>("analisar_url", {
        url: urlLimpa,
      });

      aoConcluirAnalise(resultado);
    } catch (erro) {
      definirMensagemErro(
        typeof erro === "string" ? erro : "Não foi possível carregar as informações do link."
      );
    } finally {
      definirEstaCarregando(false);
    }
  };

  const lidarComTeclaPressionada = (evento: React.KeyboardEvent<HTMLInputElement>) => {
    if (evento.key === "Enter" && !estaCarregando) {
      lidarComAnalise();
    }
  };

  return (
    <Card className="mb-4">
      <CardHeader>
        <CardTitle className="text-sm font-semibold text-slate-900">
          <Search className="h-4 w-4 text-orange-600" />
          Link do YouTube / YouTube Music
        </CardTitle>
        <CardDescription>
          Cole a URL de uma música, vídeo ou playlist para listar os arquivos disponíveis.
        </CardDescription>
      </CardHeader>
      <CardContent>
        <div className="flex gap-2">
          <Input
            type="text"
            placeholder="https://music.youtube.com/watch?v=... ou https://www.youtube.com/playlist?list=..."
            value={urlDigitada}
            onChange={(e) => definirUrlDigitada(e.target.value)}
            onKeyDown={lidarComTeclaPressionada}
            disabled={estaCarregando}
            className="flex-1"
          />
          <Button
            type="button"
            onClick={lidarComAnalise}
            disabled={estaCarregando || !urlDigitada.trim()}
          >
            {estaCarregando ? (
              <>
                <Loader2 className="h-4 w-4 animate-spin" />
                Analisando...
              </>
            ) : (
              <>
                <Search className="h-4 w-4" />
                Analisar Link
              </>
            )}
          </Button>
        </div>

        {mensagemErro && (
          <div className="mt-3 flex items-center gap-2 rounded-sm bg-red-50 p-2 text-xs font-medium text-red-700 border border-red-200">
            <AlertCircle className="h-4 w-4 shrink-0 text-red-600" />
            <span>{mensagemErro}</span>
          </div>
        )}
      </CardContent>
    </Card>
  );
};
