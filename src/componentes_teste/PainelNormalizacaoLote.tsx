// Painel principal do módulo de Normalização de Volume em Lote (Amphion Batch Normalizer).
// Fornece controles de seleção de arquivos, diagnóstico acústico sequencial previsível (1 por 1),
// indicador visual de progresso em tempo real, atualização linha a linha e cancelamento instantâneo.

import React, { useEffect, useState, useMemo } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  EventoProgressoLote,
  ItemAudioLote,
  ParametrosNormalizacaoLote,
  ResumoProcessamentoLote,
} from "../tipos/normalizacao";
import { ControleParametrosLote } from "./ControleParametrosLote";
import { TabelaDiagnosticoAudio } from "./TabelaDiagnosticoAudio";
import { Card, CardTitle } from "../componentes_ui/Card";
import { Button } from "../componentes_ui/Button";
import { Progress } from "../componentes_ui/Progress";
import { Badge } from "../componentes_ui/Badge";
import {
  FolderOpen,
  Files,
  CheckCircle2,
  AlertCircle,
  AudioWaveform,
  Activity,
  Sparkles,
} from "lucide-react";

export const PainelNormalizacaoLote: React.FC = () => {
  // Lista de itens de áudio carregados na sessão
  const [listaItens, definirListaItens] = useState<ItemAudioLote[]>([]);
  // Parâmetros de normalização
  const [parametros, definirParametros] = useState<ParametrosNormalizacaoLote>({
    volume_alvo_lufs: -14.0,
    pico_maximo_dbtp: -1.5,
    modo_calculo: "ModoFaixa",
    sobrescrever_originais: false,
    pasta_destino_personalizada: null,
    limite_threads_paralelas: 1,
  });

  // Estados de execução
  const [emAnalise, definirEmAnalise] = useState<boolean>(false);
  const [emNormalizacao, definirEmNormalizacao] = useState<boolean>(false);
  const [carregandoArquivos, definirCarregandoArquivos] = useState<boolean>(false);
  const [progressoPercentual, definirProgressoPercentual] = useState<number>(0);
  const [mensagemProgresso, definirMensagemProgresso] = useState<string>("");
  const [mensagemSucesso, definirMensagemSucesso] = useState<string | null>(null);
  const [mensagemErro, definirMensagemErro] = useState<string | null>(null);

  // Escuta os eventos de progresso emitidos pelo backend atualizando a barra de progresso e cada linha da tabela
  useEffect(() => {
    let cancelado = false;
    let desinscrever: (() => void) | null = null;

    const configurarEscutaEventos = async () => {
      try {
        const unlisten = await listen<EventoProgressoLote>("progresso-lote", (evento) => {
          if (cancelado) return;
          const dados = evento.payload;

          if (dados.percentual !== undefined) {
            definirProgressoPercentual(dados.percentual);
          }
          if (dados.mensagem) {
            definirMensagemProgresso(dados.mensagem);
          }

          definirListaItens((itensAtuais) => {
            const index = itensAtuais.findIndex((i) => i.identificador === dados.identificador_item);
            if (index === -1) return itensAtuais;

            const itemAntigo = itensAtuais[index];
            const itemAtualizado = {
              ...itemAntigo,
              status: dados.status,
              metricas: dados.metricas !== undefined ? dados.metricas : itemAntigo.metricas,
              ganho_calculado_db:
                dados.ganho_calculado_db !== undefined
                  ? dados.ganho_calculado_db
                  : itemAntigo.ganho_calculado_db,
              risco_clipping:
                dados.risco_clipping !== undefined
                  ? (dados.risco_clipping ?? false)
                  : itemAntigo.risco_clipping,
            };

            const novaLista = [...itensAtuais];
            novaLista[index] = itemAtualizado;
            return novaLista;
          });
        });

        if (cancelado) {
          unlisten();
        } else {
          desinscrever = unlisten;
        }
      } catch (erro) {
        console.error("Falha ao registrar listener de eventos de lote:", erro);
      }
    };

    configurarEscutaEventos();

    return () => {
      cancelado = true;
      if (desinscrever) {
        desinscrever();
      }
    };
  }, []);

  // Recálculo dinâmico no frontend ao arrastar o slider ou alternar modos
  const itensComRecalculoDinamico = useMemo(() => {
    const volumeAlvo = parametros.volume_alvo_lufs;
    const modoAlbum = parametros.modo_calculo === "ModoAlbum";

    let ganhoAlbumFixo: number | null = null;
    if (modoAlbum) {
      let somaLufs = 0;
      let contador = 0;
      for (const item of listaItens) {
        if (item.metricas) {
          somaLufs += item.metricas.volume_integrado_lufs;
          contador += 1;
        }
      }
      if (contador > 0) {
        ganhoAlbumFixo = volumeAlvo - (somaLufs / contador);
      }
    }

    return listaItens.map((item) => {
      if (!item.metricas) {
        return item;
      }

      const ganho = modoAlbum && ganhoAlbumFixo != null
        ? ganhoAlbumFixo
        : volumeAlvo - item.metricas.volume_integrado_lufs;

      const picoPrevisto = item.metricas.pico_real_dbtp + ganho;
      const riscoClipping = picoPrevisto > -0.5;

      if (
        item.ganho_calculado_db === ganho &&
        item.risco_clipping === riscoClipping
      ) {
        return item;
      }

      return {
        ...item,
        ganho_calculado_db: ganho,
        risco_clipping: riscoClipping,
      };
    });
  }, [listaItens, parametros.volume_alvo_lufs, parametros.modo_calculo]);

  // Abre diálogo nativo para carregar pasta completa
  const lidarComSelecaoPasta = async () => {
    definirCarregandoArquivos(true);
    definirMensagemErro(null);
    definirMensagemSucesso(null);
    definirProgressoPercentual(0);
    definirMensagemProgresso("");

    try {
      const pasta = await invoke<string | null>("selecionar_pasta_dialogo_normalizador");
      if (pasta) {
        const itensEncontrados = await invoke<ItemAudioLote[]>("escanear_arquivos_audio", {
          caminhoDiretorio: pasta,
          arquivosAvulsos: null,
        });

        if (itensEncontrados.length === 0) {
          definirMensagemErro("Nenhum arquivo de áudio suportado (.mp3, .flac, .m4a, .wav) foi encontrado na pasta.");
        } else {
          definirListaItens(itensEncontrados);
          definirMensagemSucesso(`${itensEncontrados.length} faixas de áudio carregadas com sucesso.`);
        }
      }
    } catch (erro) {
      definirMensagemErro(typeof erro === "string" ? erro : "Erro ao escanear pasta.");
    } finally {
      definirCarregandoArquivos(false);
    }
  };

  // Abre diálogo nativo para selecionar múltiplos arquivos soltos
  const lidarComSelecaoArquivosSoltos = async () => {
    definirCarregandoArquivos(true);
    definirMensagemErro(null);
    definirMensagemSucesso(null);
    definirProgressoPercentual(0);
    definirMensagemProgresso("");

    try {
      const caminhosArquivos = await invoke<string[] | null>("selecionar_arquivos_dialogo");
      if (caminhosArquivos && caminhosArquivos.length > 0) {
        const itensEncontrados = await invoke<ItemAudioLote[]>("escanear_arquivos_audio", {
          caminhoDiretorio: null,
          arquivosAvulsos: caminhosArquivos,
        });

        definirListaItens(itensEncontrados);
        definirMensagemSucesso(`${itensEncontrados.length} arquivos selecionados carregados com sucesso.`);
      }
    } catch (erro) {
      definirMensagemErro(typeof erro === "string" ? erro : "Erro ao carregar arquivos selecionados.");
    } finally {
      definirCarregandoArquivos(false);
    }
  };

  // Executa o Passo 1: Medição rápida acústica sequencial 1 a 1
  const lidarComPasso1 = async () => {
    definirEmAnalise(true);
    definirMensagemErro(null);
    definirMensagemSucesso(null);
    definirProgressoPercentual(0);
    definirMensagemProgresso("Iniciando medição de volume sequencial...");

    try {
      const itensAtualizados = await invoke<ItemAudioLote[]>("analisar_metricas_lote", {
        itens: itensComRecalculoDinamico,
        volumeAlvoLufs: parametros.volume_alvo_lufs,
        picoMaximoDbtp: parametros.pico_maximo_dbtp,
        modoCalculo: parametros.modo_calculo,
      });

      definirListaItens(itensAtualizados);
      definirProgressoPercentual(100);
      definirMensagemSucesso("Medição acústica concluída com sucesso! Todos os volumes foram diagnosticados.");
    } catch (erro) {
      definirMensagemErro(typeof erro === "string" ? erro : "Erro ao executar medição acústica.");
    } finally {
      definirEmAnalise(false);
    }
  };

  // Executa o Passo 2: Aplicação do ganho linear sequencial 1 a 1
  const lidarComPasso2 = async () => {
    const itensParaProcessar = itensComRecalculoDinamico.filter((i) => i.selecionado && i.metricas != null);

    if (itensParaProcessar.length === 0) {
      alert("Nenhum item analisado está selecionado para normalização.");
      return;
    }

    if (parametros.sobrescrever_originais) {
      const confirmar = window.confirm(
        "Atenção: A opção de SOBRESCREVER arquivos originais está ativada. Deseja prosseguir?"
      );
      if (!confirmar) return;
    }

    definirEmNormalizacao(true);
    definirMensagemErro(null);
    definirMensagemSucesso(null);
    definirProgressoPercentual(0);
    definirMensagemProgresso("Iniciando aplicação de ganho sequencial...");

    try {
      const resumo = await invoke<ResumoProcessamentoLote>("aplicar_normalizacao_lote", {
        itens: itensComRecalculoDinamico,
        parametros,
      });

      definirProgressoPercentual(100);
      definirMensagemSucesso(
        `Normalização concluída! ${resumo.itens_sucesso} de ${resumo.total_itens} faixas processadas com sucesso em ${resumo.tempo_total_segundos.toFixed(1)}s.`
      );
    } catch (erro) {
      definirMensagemErro(typeof erro === "string" ? erro : "Erro durante a aplicação da normalização.");
    } finally {
      definirEmNormalizacao(false);
    }
  };

  // Cancela imediatamente qualquer operação ativa no lote
  const lidarComCancelarExecucao = async () => {
    try {
      await invoke("cancelar_processamento_lote");
      definirMensagemErro("Operação cancelada pelo usuário.");
      definirEmAnalise(false);
      definirEmNormalizacao(false);
      definirMensagemProgresso("Processamento cancelado.");
    } catch (erro) {
      console.error("Erro ao cancelar lote:", erro);
    }
  };

  const alternarSelecaoItem = React.useCallback((indice: number) => {
    definirListaItens((atuais) =>
      atuais.map((item, i) =>
        i === indice ? { ...item, selecionado: !item.selecionado } : item
      )
    );
  }, []);

  const selecionarTodosItens = React.useCallback(() => {
    definirListaItens((atuais) =>
      atuais.map((item) => (item.selecionado ? item : { ...item, selecionado: true }))
    );
  }, []);

  const desmarcarTodosItens = React.useCallback(() => {
    definirListaItens((atuais) =>
      atuais.map((item) => (!item.selecionado ? item : { ...item, selecionado: false }))
    );
  }, []);

  const possuiItensAnalisados = useMemo(() => itensComRecalculoDinamico.some((i) => i.metricas != null), [itensComRecalculoDinamico]);
  const totalSelecionados = useMemo(() => itensComRecalculoDinamico.filter((i) => i.selecionado).length, [itensComRecalculoDinamico]);
  const emExecucao = emAnalise || emNormalizacao;

  return (
    <div className="space-y-3 w-full pb-4">
      {/* 1. Barra de Ações Rápidas de Entrada */}
      <Card className="p-3">
        <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
          <div>
            <CardTitle className="text-base font-bold text-slate-900 tracking-tight flex items-center gap-2">
              <AudioWaveform className="h-5 w-5 text-orange-600" />
              Normalizador de Volume em Lote Independente
            </CardTitle>
            <p className="text-xs text-slate-600 font-normal mt-0.5">
              Diagnostique e iguale o volume sonoro das suas músicas locais usando o padrão EBU R128 (LUFS) faixa a faixa em ordem sequencial.
            </p>
          </div>

          <div className="flex gap-2 shrink-0">
            <Button
              type="button"
              variante="secundario"
              onClick={lidarComSelecaoPasta}
              disabled={emExecucao || carregandoArquivos}
            >
              <FolderOpen className="h-4 w-4" />
              {carregandoArquivos ? "Carregando..." : "Selecionar Pasta..."}
            </Button>

            <Button
              type="button"
              variante="secundario"
              onClick={lidarComSelecaoArquivosSoltos}
              disabled={emExecucao || carregandoArquivos}
            >
              <Files className="h-4 w-4" />
              Selecionar Arquivos...
            </Button>
          </div>
        </div>
      </Card>

      {/* 2. Indicador Visual de Progresso em Tempo Real */}
      {emExecucao && (
        <Card className="p-3 border-orange-200 bg-orange-50/50">
          <div className="space-y-2">
            <div className="flex items-center justify-between text-xs">
              <div className="flex items-center gap-2 font-semibold text-orange-600">
                {emAnalise ? (
                  <Activity className="h-4 w-4 animate-pulse text-orange-600" />
                ) : (
                  <Sparkles className="h-4 w-4 animate-spin text-emerald-600" />
                )}
                <span>{emAnalise ? "Medindo Volume Acústico..." : "Aplicando Ganho Linear..."}</span>
              </div>
              <Badge variante="padrao" className="font-mono text-xs">
                {progressoPercentual.toFixed(0)}%
              </Badge>
            </div>

            <Progress valor={progressoPercentual} variante={emAnalise ? "padrao" : "sucesso"} />

            {mensagemProgresso && (
              <p className="text-xs text-slate-700 font-mono truncate">
                {mensagemProgresso}
              </p>
            )}
          </div>
        </Card>
      )}

      {mensagemSucesso && !emExecucao && (
        <div className="flex items-center gap-2 rounded-sm bg-emerald-50 p-2 text-xs font-medium text-emerald-800 border border-emerald-200">
          <CheckCircle2 className="h-4 w-4 shrink-0 text-emerald-600" />
          <span>{mensagemSucesso}</span>
        </div>
      )}

      {mensagemErro && !emExecucao && (
        <div className="flex items-center gap-2 rounded-sm bg-red-50 p-2 text-xs font-medium text-red-800 border border-red-200">
          <AlertCircle className="h-4 w-4 shrink-0 text-red-600" />
          <span>{mensagemErro}</span>
        </div>
      )}

      {/* 3. Painel de Parâmetros e Sliders */}
      <ControleParametrosLote
        parametros={parametros}
        aoAlterarParametros={definirParametros}
        aoDispararPasso1={lidarComPasso1}
        aoDispararPasso2={lidarComPasso2}
        aoCancelarExecucao={lidarComCancelarExecucao}
        emAnalise={emAnalise}
        emNormalizacao={emNormalizacao}
        possuiItensAnalisados={possuiItensAnalisados}
        totalSelecionados={totalSelecionados}
      />

      {/* 4. Tabela de Métricas Acústicas e Diagnóstico */}
      <TabelaDiagnosticoAudio
        itens={itensComRecalculoDinamico}
        aoAlternarSelecaoItem={alternarSelecaoItem}
        aoSelecionarTodos={selecionarTodosItens}
        aoDesmarcarTodos={desmarcarTodosItens}
      />
    </div>
  );
};
