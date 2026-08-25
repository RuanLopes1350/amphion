// Componente de monitoramento de downloads padronizado com shadcn/ui e ícones Lucide.
// A fila é incremental: itens já enviados ao backend (`itensEnfileirados`) nunca são substituídos
// por uma nova análise de link — cada clique em "Adicionar à Fila" apenas soma novos itens
// selecionados que ainda não foram enfileirados, e o processamento em andamento nunca é reiniciado.

import React, { useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { ConfiguracoesUsuario, ItemMidia, ProgressoDownload } from "../tipos/modelos_backend";
import { Card, CardHeader, CardTitle, CardContent } from "../componentes_ui/Card";
import { Button } from "../componentes_ui/Button";
import { Badge } from "../componentes_ui/Badge";
import { Progress } from "../componentes_ui/Progress";
import { PipelineEtapas } from "../componentes_ui/PipelineEtapas";
import { ModalConfirmacao } from "../componentes_ui/ModalConfirmacao";
import {
  DownloadCloud,
  Play,
  Pause,
  Square,
  RotateCw,
  X,
  CheckCircle2,
  AlertTriangle,
  Info,
  AudioLines,
  PackageCheck,
  Plus,
} from "lucide-react";

interface PropriedadesMonitorProgresso {
  itens: ItemMidia[];
  configuracoes: ConfiguracoesUsuario;
  estaAnalisando: boolean;
  aoAtualizarContagemFila?: (totalNaFila: number) => void;
}

const ESTAGIOS_ATIVOS = new Set(["na_fila", "conectando", "baixando", "convertendo", "finalizando"]);

export const MonitorProgresso: React.FC<PropriedadesMonitorProgresso> = ({
  itens,
  configuracoes,
  estaAnalisando,
  aoAtualizarContagemFila,
}) => {
  const [mapaProgresso, definirMapaProgresso] = useState<Record<string, ProgressoDownload>>({});
  const [itensEnfileirados, definirItensEnfileirados] = useState<ItemMidia[]>([]);

  // Avisa o componente pai (para o contador da sidebar) sempre que o tamanho real da fila muda —
  // a fila sobrevive à limpeza da lista de "Mídias Encontradas", então o contador não pode
  // depender apenas de `itens`.
  useEffect(() => {
    aoAtualizarContagemFila?.(itensEnfileirados.length);
  }, [itensEnfileirados.length, aoAtualizarContagemFila]);
  const [filaPausada, definirFilaPausada] = useState<boolean>(false);
  const [statusGeral, definirStatusGeral] = useState<string | null>(null);
  const [modalCancelarAberto, definirModalCancelarAberto] = useState<boolean>(false);

  useEffect(() => {
    let cancelamentoListener: (() => void) | null = null;

    const configurarEscutaEventos = async () => {
      try {
        const desinscrever = await listen<ProgressoDownload>("progresso-item", (evento) => {
          const dadosProgresso = evento.payload;
          definirMapaProgresso((anterior) => ({
            ...anterior,
            [dadosProgresso.identificador_item]: dadosProgresso,
          }));
        });

        cancelamentoListener = desinscrever;
      } catch (erro) {
        console.error("Falha ao registrar listener do Tauri:", erro);
      }
    };

    configurarEscutaEventos();

    return () => {
      if (cancelamentoListener) {
        cancelamentoListener();
      }
    };
  }, []);

  // Identificadores já enviados ao backend nesta sessão — nunca reenviados, mesmo que a lista de
  // "Mídias Encontradas" acima seja limpa ou refeita com novas análises de link.
  const idsEnfileirados = useMemo(
    () => new Set(itensEnfileirados.map((item) => item.identificador)),
    [itensEnfileirados]
  );

  // Itens marcados na tabela acima que ainda não fazem parte da fila — é isso, e só isso, que o
  // botão "Adicionar à Fila" envia a cada clique.
  const itensNovosSelecionados = useMemo(
    () => itens.filter((item) => item.selecionado_para_download && !idsEnfileirados.has(item.identificador)),
    [itens, idsEnfileirados]
  );

  const lidarComAdicionarNaFila = async () => {
    if (itensNovosSelecionados.length === 0) {
      alert("Selecione pelo menos um item novo para adicionar à fila.");
      return;
    }

    const novosItens = itensNovosSelecionados;

    try {
      await invoke("enfileirar_itens", {
        itens: novosItens,
        configuracoes,
      });

      // Adiciona à fila local imediatamente (otimista) — o backend processa em background e os
      // eventos de progresso vão atualizando cada item a partir daqui.
      definirItensEnfileirados((anteriores) => [...anteriores, ...novosItens]);
      definirStatusGeral(
        `${novosItens.length} ${novosItens.length === 1 ? "item adicionado" : "itens adicionados"} à fila.`
      );
    } catch (erro) {
      definirStatusGeral(
        `Falha ao adicionar itens à fila: ${typeof erro === "string" ? erro : JSON.stringify(erro)}`
      );
    }
  };

  const lidarComAlternarPausa = async () => {
    try {
      if (filaPausada) {
        await invoke("retomar_downloads");
        definirFilaPausada(false);
        definirStatusGeral("Fila retomada.");
      } else {
        await invoke("pausar_downloads");
        definirFilaPausada(true);
        definirStatusGeral("Fila pausada pelo usuário.");
      }
    } catch (erro) {
      console.error("Erro ao pausar/retomar:", erro);
    }
  };

  const lidarComCancelarFila = () => {
    definirModalCancelarAberto(true);
  };

  const confirmarCancelamentoFila = async () => {
    try {
      await invoke("cancelar_todos_downloads");
      definirStatusGeral("Cancelamento solicitado.");
    } catch (erro) {
      console.error("Erro ao cancelar:", erro);
    }
  };

  const lidarComCancelarItemIndividual = async (identificadorItem: string) => {
    try {
      await invoke("cancelar_item_download", {
        identificadorItem,
      });
    } catch (erro) {
      console.error(`Erro ao cancelar item ${identificadorItem}:`, erro);
    }
  };

  const lidarComRetentarItem = async (item: ItemMidia) => {
    try {
      definirMapaProgresso((anterior) => ({
        ...anterior,
        [item.identificador]: {
          identificador_item: item.identificador,
          estagio: "conectando",
          etapa_atual: "Retentando...",
          percentual_concluido: 2.0,
          percentual_etapa: 0,
          velocidade_download: "",
        },
      }));

      await invoke("retentar_item_download", {
        item,
        configuracoes,
      });
    } catch (erro) {
      console.error(`Erro ao retentar ${item.identificador}:`, erro);
    }
  };

  // O painel continua visível enquanto houver qualquer coisa na fila, mesmo que a lista de
  // "Mídias Encontradas" acima já tenha sido limpa pelo usuário.
  if (itens.length === 0 && itensEnfileirados.length === 0) {
    return null;
  }

  // Resumo agregado da fila por fase real do pipeline, calculado a partir dos eventos tipados
  // recebidos do backend — evita tentar somar strings heterogêneas de velocidade por item.
  const resumoPorFase = itensEnfileirados.reduce(
    (contagem, item) => {
      const estagio = mapaProgresso[item.identificador]?.estagio ?? "na_fila";
      if (estagio === "na_fila" || estagio === "conectando") contagem.naFila += 1;
      else if (estagio === "baixando") contagem.baixando += 1;
      else if (estagio === "convertendo") contagem.convertendo += 1;
      else if (estagio === "finalizando") contagem.finalizando += 1;
      else if (estagio === "concluido") contagem.concluidos += 1;
      else if (estagio === "erro") contagem.erros += 1;
      return contagem;
    },
    { naFila: 0, baixando: 0, convertendo: 0, finalizando: 0, concluidos: 0, erros: 0 }
  );

  const filaTemAtividade = itensEnfileirados.some((item) =>
    ESTAGIOS_ATIVOS.has(mapaProgresso[item.identificador]?.estagio ?? "na_fila")
  );

  return (
    <Card className="mb-4">
      <CardHeader className="flex flex-row items-center justify-between pb-3">
        <div>
          <CardTitle className="text-sm font-semibold text-slate-900">
            <DownloadCloud className="h-4 w-4 text-orange-600" />
            Fila de Processamento e Download
          </CardTitle>
          <div className="mt-1 flex flex-wrap items-center gap-1.5">
            <Badge variante="secundario" className="text-[11px] font-medium">
              {configuracoes.downloads_simultaneos === 1
                ? "1 download por vez"
                : `${configuracoes.downloads_simultaneos} downloads simultâneos`}
            </Badge>
            <Badge variante="secundario" className="text-[11px] font-medium">
              {configuracoes.conversoes_simultaneas === 0
                ? "Conversão automática"
                : `${configuracoes.conversoes_simultaneas} conversões simultâneas`}
            </Badge>

            {resumoPorFase.baixando > 0 && (
              <Badge variante="padrao" className="text-[11px] font-medium gap-1">
                <DownloadCloud className="h-3 w-3" />
                {resumoPorFase.baixando} baixando
              </Badge>
            )}
            {resumoPorFase.convertendo > 0 && (
              <Badge variante="padrao" className="text-[11px] font-medium gap-1">
                <AudioLines className="h-3 w-3" />
                {resumoPorFase.convertendo} convertendo
              </Badge>
            )}
            {resumoPorFase.finalizando > 0 && (
              <Badge variante="padrao" className="text-[11px] font-medium gap-1">
                <PackageCheck className="h-3 w-3" />
                {resumoPorFase.finalizando} finalizando
              </Badge>
            )}
            {resumoPorFase.concluidos > 0 && (
              <Badge variante="sucesso" className="text-[11px] font-medium gap-1">
                <CheckCircle2 className="h-3 w-3" />
                {resumoPorFase.concluidos} concluídos
              </Badge>
            )}
            {resumoPorFase.erros > 0 && (
              <Badge variante="destrutivo" className="text-[11px] font-medium gap-1">
                <AlertTriangle className="h-3 w-3" />
                {resumoPorFase.erros} com erro
              </Badge>
            )}
          </div>
        </div>

        <div className="flex gap-2">
          <Button
            type="button"
            onClick={lidarComAdicionarNaFila}
            disabled={itensNovosSelecionados.length === 0 || estaAnalisando}
          >
            {itensEnfileirados.length > 0 ? (
              <Plus className="h-4 w-4" />
            ) : (
              <Play className="h-4 w-4" />
            )}
            {itensEnfileirados.length > 0 ? "Adicionar à Fila" : "Baixar Itens"}
            {itensNovosSelecionados.length > 0 ? ` (${itensNovosSelecionados.length})` : ""}
          </Button>

          {filaTemAtividade && (
            <>
              <Button
                type="button"
                variante={filaPausada ? "sucesso" : "secundario"}
                onClick={lidarComAlternarPausa}
              >
                {filaPausada ? (
                  <>
                    <Play className="h-4 w-4" />
                    Retomar Fila
                  </>
                ) : (
                  <>
                    <Pause className="h-4 w-4" />
                    Pausar Fila
                  </>
                )}
              </Button>

              <Button
                type="button"
                variante="destrutivo"
                onClick={lidarComCancelarFila}
              >
                <Square className="h-4 w-4" />
                Cancelar Tudo
              </Button>
            </>
          )}
        </div>
      </CardHeader>

      <CardContent>
        {statusGeral && (
          <div
            className={`mb-3 flex items-center gap-2 rounded-sm p-2 text-xs font-medium border ${
              filaPausada
                ? "bg-amber-50 text-amber-800 border-amber-200"
                : "bg-orange-50 text-orange-600 border-orange-200"
            }`}
          >
            {filaPausada ? (
              <Pause className="h-4 w-4 shrink-0 text-amber-600" />
            ) : (
              <Info className="h-4 w-4 shrink-0 text-orange-600" />
            )}
            <span>{statusGeral}</span>
          </div>
        )}

        {itensEnfileirados.length === 0 ? (
          <p className="py-6 text-center text-xs text-slate-500">
            Nenhum item na fila ainda. Selecione itens acima e clique em "Baixar Itens".
          </p>
        ) : (
          <div className="flex flex-col gap-2.5 max-h-[300px] overflow-y-auto">
            {itensEnfileirados.map((item) => {
              const progresso = mapaProgresso[item.identificador];
              const estagio = progresso?.estagio ?? "na_fila";
              const etapa = progresso ? progresso.etapa_atual : "Na fila";
              const percentual = progresso ? Math.round(progresso.percentual_concluido) : 0;
              const percentualEtapa = progresso?.percentual_etapa ?? 0;
              const velocidade = progresso?.velocidade_download || "";
              const erro = progresso?.mensagem_erro;
              const estaConcluido = estagio === "concluido";
              const estaCancelado = estagio === "cancelado";
              const estaComErro = estagio === "erro" || erro != null;
              const estaNaFila = estagio === "na_fila";

              return (
                <div
                  key={item.identificador}
                  className={`rounded-sm border p-3 transition-colors ${
                    estaComErro
                      ? "bg-red-50/60 border-red-200"
                      : estaConcluido
                      ? "bg-emerald-50/60 border-emerald-200"
                      : estaCancelado
                      ? "bg-slate-50 border-slate-200 opacity-60"
                      : "bg-slate-100 border-slate-200"
                  }`}
                >
                  <div className="flex items-center justify-between mb-2">
                    <span className="text-xs font-semibold text-slate-900 truncate max-w-[65%]">
                      {item.indice_na_playlist ? `${item.indice_na_playlist}. ` : ""}
                      {item.titulo_original}
                    </span>

                    <div className="flex items-center gap-2">
                      <span
                        className={`text-xs font-semibold ${
                          estaComErro
                            ? "text-red-700"
                            : estaCancelado
                            ? "text-slate-500"
                            : estaConcluido
                            ? "text-emerald-700 flex items-center gap-1"
                            : "text-orange-600"
                        }`}
                      >
                        {estaConcluido && <CheckCircle2 className="h-3.5 w-3.5 inline text-emerald-600" />}
                        {etapa} {velocidade ? `(${velocidade})` : ""}
                      </span>

                      {!estaConcluido && !estaCancelado && (
                        <Button
                          type="button"
                          variante="fantasma"
                          tamanho="sm"
                          className="h-6 px-2 text-[11px] text-red-700 hover:bg-red-100 hover:text-red-800"
                          onClick={() => lidarComCancelarItemIndividual(item.identificador)}
                          title="Cancelar esta faixa"
                        >
                          <X className="h-3 w-3" />
                          Cancelar
                        </Button>
                      )}

                      {(estaComErro || estaCancelado) && (
                        <Button
                          type="button"
                          variante="secundario"
                          tamanho="sm"
                          className="h-6 px-2 text-[11px] font-semibold text-orange-600 border-orange-200 bg-orange-50 hover:bg-orange-100"
                          onClick={() => lidarComRetentarItem(item)}
                          title="Retentar download desta faixa"
                        >
                          <RotateCw className="h-3 w-3" />
                          Retentar
                        </Button>
                      )}
                    </div>
                  </div>

                  {!estaNaFila && (
                    <PipelineEtapas
                      estagio={estagio}
                      percentualEtapa={percentualEtapa}
                      className="mb-2"
                    />
                  )}

                  <div className="flex items-center gap-2">
                    <Progress
                      valor={percentual}
                      variante={
                        estaComErro
                          ? "erro"
                          : estaConcluido
                          ? "sucesso"
                          : "padrao"
                      }
                      className="flex-1"
                    />
                    <span className="text-[10px] font-mono font-semibold text-slate-500 w-8 text-right shrink-0">
                      {percentual}%
                    </span>
                  </div>

                  {erro && (
                    <div className="mt-2 flex items-center gap-1.5 text-[11px] font-medium text-red-700">
                      <AlertTriangle className="h-3.5 w-3.5 shrink-0" />
                      <span>{erro}</span>
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </CardContent>

      <ModalConfirmacao
        aberto={modalCancelarAberto}
        titulo="Cancelar itens restantes?"
        descricao="Os itens ainda não processados serão cancelados. As faixas já baixadas e convertidas serão mantidas na pasta de destino."
        textoConfirmar="Cancelar itens"
        textoCancelar="Voltar"
        variante="destrutivo"
        aoConfirmar={confirmarCancelamentoFila}
        aoFechar={() => definirModalCancelarAberto(false)}
      />
    </Card>
  );
};
