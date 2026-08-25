// Componente principal da aplicação Amphion com suporte a abas de Downloads, Normalizador de Volume em Lote e Configurações.

import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { PainelEntradaUrl } from "./componentes_teste/PainelEntradaUrl";
import { TabelaItensPlaylist } from "./componentes_teste/TabelaItensPlaylist";
import { PainelConfiguracoes } from "./componentes_teste/PainelConfiguracoes";
import { MonitorProgresso } from "./componentes_teste/MonitorProgresso";
import { PainelNormalizacaoLote } from "./componentes_teste/PainelNormalizacaoLote";
import { ConfiguracoesUsuario, InformacaoLink, ItemMidia } from "./tipos/modelos_backend";
import { BarraSuperior } from "./componentes_ui/BarraSuperior";
import { BarraLateral, AbaNavegacao } from "./componentes_ui/BarraLateral";
import { BarraStatus } from "./componentes_ui/BarraStatus";

function App() {
  const [abaAtiva, definirAbaAtiva] = useState<AbaNavegacao>("downloads");
  const [listaItens, definirListaItens] = useState<ItemMidia[]>([]);
  const [tituloPlaylist, definirTituloPlaylist] = useState<string | null>(null);
  const [estaAnalisando, definirEstaAnalisando] = useState<boolean>(false);
  // Tamanho real da fila de processamento (sobrevive à limpeza da lista "Mídias Encontradas"),
  // usado para o contador de itens na sidebar continuar refletindo downloads ainda em andamento.
  const [totalNaFila, definirTotalNaFila] = useState<number>(0);
  const lidarComAtualizarContagemFila = useCallback((total: number) => {
    definirTotalNaFila(total);
  }, []);

  const [configuracoes, definirConfiguracoes] = useState<ConfiguracoesUsuario>({
    diretorio_destino_padrao: "",
    formato_padrao: "mp3",
    template_nome_arquivo: "{indice} - {canal} - {titulo}",
    modo_nivelamento: "normalizacao_loudnorm",
    valor_alvo_lufs: -14.0,
    valor_ganho_db: 0.0,
    embutir_capa: true,
    embutir_metadados: true,
    numero_conexoes_aria2c: 16,
    downloads_simultaneos: 1,
    conversoes_simultaneas: 2,
  });

  useEffect(() => {
    const carregarConfiguracoesSalvas = async () => {
      try {
        const configs = await invoke<ConfiguracoesUsuario>("carregar_configuracoes");
        if (configs) {
          definirConfiguracoes(configs);
        }
      } catch (erro) {
        console.error("Erro ao carregar configurações salvas no disco:", erro);
      }
    };

    carregarConfiguracoesSalvas();
  }, []);

  const lidarComConclusaoAnalise = (infoLink: InformacaoLink) => {
    // Cada análise substitui normalmente a listagem de "Mídias Encontradas" — é só a fila de
    // processamento (MonitorProgresso) que é incremental. Itens já enviados à fila permanecem lá
    // mesmo que a listagem acima seja substituída ou limpa, então nada se perde.
    definirListaItens(infoLink.itens);
    definirTituloPlaylist(infoLink.titulo_playlist || null);
  };

  const lidarComLimparLista = () => {
    definirListaItens([]);
    definirTituloPlaylist(null);
  };

  const alternarSelecaoItem = (indice: number) => {
    definirListaItens((itensAtuais) =>
      itensAtuais.map((item, i) =>
        i === indice
          ? { ...item, selecionado_para_download: !item.selecionado_para_download }
          : item
      )
    );
  };

  const selecionarTodosItens = () => {
    definirListaItens((itensAtuais) =>
      itensAtuais.map((item) => ({ ...item, selecionado_para_download: true }))
    );
  };

  const desmarcarTodosItens = () => {
    definirListaItens((itensAtuais) =>
      itensAtuais.map((item) => ({ ...item, selecionado_para_download: false }))
    );
  };

  return (
    <div className="flex flex-col h-screen w-screen bg-slate-50 text-slate-900 select-none overflow-hidden">
      {/* Tira de chrome nativo: arraste + minimizar/maximizar/fechar, isolada do resto da UI */}
      <BarraSuperior />

      <div className="flex flex-1 overflow-hidden">
        {/* Navegação principal (substitui as antigas abas horizontais) */}
        <BarraLateral
          abaAtiva={abaAtiva}
          aoMudarAba={definirAbaAtiva}
          totalItensDownload={Math.max(listaItens.length, totalNaFila)}
        />

        {/* Conteúdo Principal */}
        <main className="flex-1 overflow-y-auto p-3 w-full">
          {abaAtiva === "downloads" && (
            <div className="space-y-3 w-full">
              <PainelEntradaUrl
                aoConcluirAnalise={lidarComConclusaoAnalise}
                estaCarregando={estaAnalisando}
                definirEstaCarregando={definirEstaAnalisando}
              />

              <TabelaItensPlaylist
                itens={listaItens}
                aoAlternarSelecaoItem={alternarSelecaoItem}
                aoSelecionarTodos={selecionarTodosItens}
                aoDesmarcarTodos={desmarcarTodosItens}
                aoLimparLista={lidarComLimparLista}
                tituloPlaylist={tituloPlaylist}
              />

              <MonitorProgresso
                itens={listaItens}
                configuracoes={configuracoes}
                estaAnalisando={estaAnalisando}
                aoAtualizarContagemFila={lidarComAtualizarContagemFila}
              />
            </div>
          )}

          {abaAtiva === "normalizador" && <PainelNormalizacaoLote />}

          {abaAtiva === "configuracoes" && (
            <PainelConfiguracoes
              configuracoes={configuracoes}
              aoAtualizarConfiguracoes={definirConfiguracoes}
            />
          )}
        </main>
      </div>

      {/* Barra de status inferior com leitura ao vivo da fila */}
      <BarraStatus />
    </div>
  );
}

export default App;
