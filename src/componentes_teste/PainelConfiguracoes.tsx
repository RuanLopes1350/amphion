// Componente da aba de configurações em tela cheia (full-width) com padrão desktop nativo e shadcn/ui.

import React, { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ConfiguracoesUsuario, FormatoSaida, ModoNivelamento } from "../tipos/modelos_backend";
import { Card, CardHeader, CardTitle, CardDescription, CardContent } from "../componentes_ui/Card";
import { Input } from "../componentes_ui/Input";
import { Select } from "../componentes_ui/Select";
import { Button } from "../componentes_ui/Button";
import {
  Table,
  TableHeader,
  TableBody,
  TableRow,
  TableHead,
  TableCell,
} from "../componentes_ui/Table";
import {
  Folder,
  Save,
  Tag,
  Volume2,
  Zap,
  Check,
  AlertCircle,
  FolderSearch,
} from "lucide-react";

interface PropriedadesPainelConfiguracoes {
  configuracoes: ConfiguracoesUsuario;
  aoAtualizarConfiguracoes: (novasConfiguracoes: ConfiguracoesUsuario) => void;
}

export const PainelConfiguracoes: React.FC<PropriedadesPainelConfiguracoes> = ({
  configuracoes,
  aoAtualizarConfiguracoes,
}) => {
  const [mensagemSucesso, definirMensagemSucesso] = useState<string | null>(null);
  const [mensagemErro, definirMensagemErro] = useState<string | null>(null);
  const [salvando, definirSalvando] = useState<boolean>(false);
  const [selecionandoPasta, definirSelecionandoPasta] = useState<boolean>(false);

  const lidarComSelecaoPasta = async () => {
    definirSelecionandoPasta(true);
    try {
      const pastaEscolhida = await invoke<string | null>("selecionar_pasta_dialogo");
      if (pastaEscolhida) {
        const novasConfigs = {
          ...configuracoes,
          diretorio_destino_padrao: pastaEscolhida,
        };
        aoAtualizarConfiguracoes(novasConfigs);
        await invoke("salvar_configuracoes", { configuracoes: novasConfigs });
      }
    } catch (erro) {
      definirMensagemErro(
        typeof erro === "string" ? erro : "Erro ao abrir o seletor de pastas."
      );
    } finally {
      definirSelecionandoPasta(false);
    }
  };

  const lidarComSalvar = async () => {
    definirSalvando(true);
    definirMensagemSucesso(null);
    definirMensagemErro(null);

    try {
      await invoke("salvar_configuracoes", {
        configuracoes,
      });
      definirMensagemSucesso("Preferências salvas com sucesso no disco!");
      setTimeout(() => definirMensagemSucesso(null), 3000);
    } catch (erro) {
      definirMensagemErro(
        typeof erro === "string" ? erro : "Erro ao gravar configurações."
      );
    } finally {
      definirSalvando(false);
    }
  };

  const inserirTagNoTemplate = (tag: string) => {
    const templateAtual = configuracoes.template_nome_arquivo;
    const novoTemplate = templateAtual ? `${templateAtual} - ${tag}` : tag;
    aoAtualizarConfiguracoes({
      ...configuracoes,
      template_nome_arquivo: novoTemplate,
    });
  };

  const gerarExemploNome = (): string => {
    const template = configuracoes.template_nome_arquivo || "{indice} - {canal} - {titulo}";
    const exemplo = template
      .replace("{indice}", "01")
      .replace("{canal}", "Daft Punk")
      .replace("{titulo}", "Get Lucky")
      .replace("{playlist}", "Random Access Memories");

    const extensao = configuracoes.formato_padrao;
    return `${exemplo}.${extensao}`;
  };

  return (
    <div className="space-y-3 w-full pb-4">
      {/* Cabeçalho da Seção Desktop Full-Width */}
      <div className="flex flex-row items-center justify-between bg-slate-100 p-3 rounded-sm border border-slate-200">
        <div>
          <h2 className="text-base font-bold text-slate-900 tracking-tight">
            Configurações do Sistema
          </h2>
          <p className="text-xs text-slate-600 font-normal mt-0.5">
            Personalize o diretório de download, padrões de nomenclatura, nivelamento de áudio e limites de rede.
          </p>
        </div>
        <Button
          type="button"
          variante="sucesso"
          onClick={lidarComSalvar}
          disabled={salvando}
        >
          <Save className="h-4 w-4" />
          {salvando ? "Salvando..." : "Salvar Preferências"}
        </Button>
      </div>

      {mensagemSucesso && (
        <div className="flex items-center gap-2 rounded-sm bg-emerald-50 p-2 text-xs font-medium text-emerald-800 border border-emerald-200">
          <Check className="h-4 w-4 shrink-0 text-emerald-600" />
          <span>{mensagemSucesso}</span>
        </div>
      )}

      {mensagemErro && (
        <div className="flex items-center gap-2 rounded-sm bg-red-50 p-2 text-xs font-medium text-red-800 border border-red-200">
          <AlertCircle className="h-4 w-4 shrink-0 text-red-600" />
          <span>{mensagemErro}</span>
        </div>
      )}

      {/* Grid de 2 Colunas para Janelas Amplas de Desktop */}
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-3">
        {/* 1. SEÇÃO DE DIRETÓRIO DE DESTINO */}
        <Card className="flex flex-col justify-between">
          <CardHeader>
            <CardTitle>
              <Folder className="h-4 w-4 text-orange-600" />
              Diretório Padrão de Download
            </CardTitle>
            <CardDescription>
              Pasta onde os arquivos processados serão salvos. Essa preferência permanece salva nas próximas inicializações.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <div className="flex gap-2">
              <Input
                type="text"
                placeholder="Deixe vazio para usar a pasta padrão 'Downloads' do sistema"
                value={configuracoes.diretorio_destino_padrao}
                onChange={(e) =>
                  aoAtualizarConfiguracoes({
                    ...configuracoes,
                    diretorio_destino_padrao: e.target.value,
                  })
                }
                className="flex-1 font-mono text-xs"
              />
              <Button
                type="button"
                variante="secundario"
                onClick={lidarComSelecaoPasta}
                disabled={selecionandoPasta}
              >
                <FolderSearch className="h-4 w-4" />
                {selecionandoPasta ? "Abrindo..." : "Procurar..."}
              </Button>
            </div>
          </CardContent>
        </Card>

        {/* 2. SEÇÃO DE DESEMPENHO E ARIA2C */}
        <Card className="flex flex-col justify-between">
          <CardHeader>
            <CardTitle>
              <Zap className="h-4 w-4 text-orange-600" />
              Desempenho de Rede e Aceleração
            </CardTitle>
            <CardDescription>
              Downloads segmentados em paralelo via <strong>aria2c</strong>, limite de fila simultânea e paralelismo de conversão via <strong>FFmpeg</strong>.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
              <div>
                <label className="text-xs font-semibold text-slate-700 block mb-1">
                  Downloads Simultâneos:
                </label>
                <Select
                  value={configuracoes.downloads_simultaneos}
                  onChange={(e) =>
                    aoAtualizarConfiguracoes({
                      ...configuracoes,
                      downloads_simultaneos: parseInt(e.target.value, 10) || 1,
                    })
                  }
                >
                  <option value="1">1 por vez</option>
                  <option value="2">2 simultâneos</option>
                  <option value="3">3 simultâneos</option>
                  <option value="4">4 simultâneos</option>
                  <option value="5">5 simultâneos</option>
                </Select>
              </div>

              <div>
                <label className="text-xs font-semibold text-slate-700 block mb-1">
                  Conexões aria2c / Faixa:
                </label>
                <Input
                  type="number"
                  min="1"
                  max="32"
                  value={configuracoes.numero_conexoes_aria2c}
                  onChange={(e) =>
                    aoAtualizarConfiguracoes({
                      ...configuracoes,
                      numero_conexoes_aria2c: parseInt(e.target.value, 10) || 16,
                    })
                  }
                  className="text-xs"
                />
              </div>

              <div>
                <label className="text-xs font-semibold text-slate-700 block mb-1">
                  Conversões Simultâneas (CPU):
                </label>
                <Select
                  value={configuracoes.conversoes_simultaneas}
                  onChange={(e) =>
                    aoAtualizarConfiguracoes({
                      ...configuracoes,
                      conversoes_simultaneas: parseInt(e.target.value, 10) || 0,
                    })
                  }
                >
                  <option value="0">Automático</option>
                  <option value="1">1 conversão</option>
                  <option value="2">2 simultâneas</option>
                  <option value="3">3 simultâneas</option>
                  <option value="4">4 simultâneas</option>
                </Select>
              </div>
            </div>
          </CardContent>
        </Card>
      </div>

      {/* 3. SEÇÃO DE FORMATO E ÁUDIO */}
      <Card>
        <CardHeader>
          <CardTitle>
            <Volume2 className="h-4 w-4 text-orange-600" />
            Formato de Saída e Nivelamento de Áudio
          </CardTitle>
          <CardDescription>
            Ajustes de conversão, codecs e normalização de volume via filtros FFmpeg.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-3">
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
            <div>
              <label className="text-xs font-semibold text-slate-700 block mb-1">
                Formato de Saída:
              </label>
              <Select
                value={configuracoes.formato_padrao}
                onChange={(e) =>
                  aoAtualizarConfiguracoes({
                    ...configuracoes,
                    formato_padrao: e.target.value as FormatoSaida,
                  })
                }
              >
                <option value="mp3">MP3 — 320 kbps (Universal)</option>
                <option value="m4a">M4A / AAC — 256 kbps (Alta Eficiência)</option>
                <option value="flac">FLAC — Lossless (Sem Perdas)</option>
                <option value="wav">WAV — PCM 16-bit Não Comprimido</option>
                <option value="mp4">MP4 — Vídeo + Áudio Integrado</option>
              </Select>
            </div>

            <div>
              <label className="text-xs font-semibold text-slate-700 block mb-1">
                Nivelamento de Volume:
              </label>
              <Select
                value={configuracoes.modo_nivelamento}
                onChange={(e) =>
                  aoAtualizarConfiguracoes({
                    ...configuracoes,
                    modo_nivelamento: e.target.value as ModoNivelamento,
                  })
                }
              >
                <option value="normalizacao_loudnorm">EBU R128 Loudnorm (Streaming -14 LUFS)</option>
                <option value="ganho_fixo_decibeis">Ganho Fixo Manual em Decibéis (dB)</option>
                <option value="desativado">Desativado (Volume Original)</option>
              </Select>
            </div>

            {configuracoes.modo_nivelamento === "normalizacao_loudnorm" && (
              <div>
                <label className="text-xs font-semibold text-slate-700 block mb-1">
                  Alvo de Sonoridade (LUFS):
                </label>
                <Input
                  type="number"
                  step="0.5"
                  value={configuracoes.valor_alvo_lufs}
                  onChange={(e) =>
                    aoAtualizarConfiguracoes({
                      ...configuracoes,
                      valor_alvo_lufs: parseFloat(e.target.value) || -14.0,
                    })
                  }
                  className="text-xs"
                />
              </div>
            )}

            {configuracoes.modo_nivelamento === "ganho_fixo_decibeis" && (
              <div>
                <label className="text-xs font-semibold text-slate-700 block mb-1">
                  Ganho Manual (+ / - dB):
                </label>
                <Input
                  type="number"
                  step="0.5"
                  value={configuracoes.valor_ganho_db}
                  onChange={(e) =>
                    aoAtualizarConfiguracoes({
                      ...configuracoes,
                      valor_ganho_db: parseFloat(e.target.value) || 0.0,
                    })
                  }
                  className="text-xs"
                />
              </div>
            )}
          </div>

          <div className="flex flex-wrap gap-6 pt-1 border-t border-slate-100">
            <label className="flex items-center gap-2 text-xs font-medium text-slate-700 cursor-pointer">
              <input
                type="checkbox"
                checked={configuracoes.embutir_capa}
                onChange={(e) =>
                  aoAtualizarConfiguracoes({
                    ...configuracoes,
                    embutir_capa: e.target.checked,
                  })
                }
                className="h-4 w-4 rounded-sm border-slate-300 text-orange-600 focus:ring-orange-600 cursor-pointer accent-orange-600"
              />
              <span>Embutir Capa em Alta Resolução (Thumbnail ID3)</span>
            </label>

            <label className="flex items-center gap-2 text-xs font-medium text-slate-700 cursor-pointer">
              <input
                type="checkbox"
                checked={configuracoes.embutir_metadados}
                onChange={(e) =>
                  aoAtualizarConfiguracoes({
                    ...configuracoes,
                    embutir_metadados: e.target.checked,
                  })
                }
                className="h-4 w-4 rounded-sm border-slate-300 text-orange-600 focus:ring-orange-600 cursor-pointer accent-orange-600"
              />
              <span>Embutir Tags de Metadados (Título, Artista e Álbum)</span>
            </label>
          </div>
        </CardContent>
      </Card>

      {/* 4. SEÇÃO DE TEMPLATE DE NOMENCLATURA */}
      <Card>
        <CardHeader>
          <CardTitle>
            <Tag className="h-4 w-4 text-orange-600" />
            Nomenclatura e Organização dos Arquivos
          </CardTitle>
          <CardDescription>
            Defina o padrão de nomenclatura utilizando variáveis automáticas.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-3">
          <div>
            <label className="text-xs font-semibold text-slate-700 block mb-1">
              Máscara / Template do Arquivo:
            </label>
            <Input
              type="text"
              value={configuracoes.template_nome_arquivo}
              onChange={(e) =>
                aoAtualizarConfiguracoes({
                  ...configuracoes,
                  template_nome_arquivo: e.target.value,
                })
              }
              placeholder="{indice} - {canal} - {titulo}"
              className="font-mono text-xs"
            />
          </div>

          <div>
            <span className="text-[11px] font-medium text-slate-500 block mb-1">
              Clique para inserir uma variável:
            </span>
            <div className="flex flex-wrap gap-1.5">
              <Button
                type="button"
                variante="secundario"
                tamanho="sm"
                className="h-6 text-xs font-mono font-medium text-orange-600 bg-orange-50 border-orange-200 hover:bg-orange-100"
                onClick={() => inserirTagNoTemplate("{indice}")}
              >
                + &#123;indice&#125;
              </Button>
              <Button
                type="button"
                variante="secundario"
                tamanho="sm"
                className="h-6 text-xs font-mono font-medium text-orange-600 bg-orange-50 border-orange-200 hover:bg-orange-100"
                onClick={() => inserirTagNoTemplate("{titulo}")}
              >
                + &#123;titulo&#125;
              </Button>
              <Button
                type="button"
                variante="secundario"
                tamanho="sm"
                className="h-6 text-xs font-mono font-medium text-orange-600 bg-orange-50 border-orange-200 hover:bg-orange-100"
                onClick={() => inserirTagNoTemplate("{canal}")}
              >
                + &#123;canal&#125;
              </Button>
              <Button
                type="button"
                variante="secundario"
                tamanho="sm"
                className="h-6 text-xs font-mono font-medium text-orange-600 bg-orange-50 border-orange-200 hover:bg-orange-100"
                onClick={() => inserirTagNoTemplate("{playlist}")}
              >
                + &#123;playlist&#125;
              </Button>
            </div>
          </div>

          {/* Tabela de Legenda Shadcn Full-Width */}
          <div className="rounded-sm border border-slate-200 overflow-hidden">
            <Table>
              <TableHeader>
                <TableRow className="bg-slate-50">
                  <TableHead className="w-28 font-semibold">Variável</TableHead>
                  <TableHead className="font-semibold">Descrição</TableHead>
                  <TableHead className="w-56 font-semibold">Exemplo Gerado</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                <TableRow>
                  <TableCell>
                    <code className="rounded-xs bg-slate-100 px-1.5 py-0.5 font-mono text-xs font-semibold text-orange-600 border border-slate-200">
                      &#123;indice&#125;
                    </code>
                  </TableCell>
                  <TableCell className="text-slate-600">Posição da faixa na playlist com zeros à esquerda</TableCell>
                  <TableCell className="font-mono text-xs text-slate-700">01, 02, 10</TableCell>
                </TableRow>
                <TableRow>
                  <TableCell>
                    <code className="rounded-xs bg-slate-100 px-1.5 py-0.5 font-mono text-xs font-semibold text-orange-600 border border-slate-200">
                      &#123;titulo&#125;
                    </code>
                  </TableCell>
                  <TableCell className="text-slate-600">Título oficial da música ou vídeo</TableCell>
                  <TableCell className="font-mono text-xs text-slate-700">Get Lucky</TableCell>
                </TableRow>
                <TableRow>
                  <TableCell>
                    <code className="rounded-xs bg-slate-100 px-1.5 py-0.5 font-mono text-xs font-semibold text-orange-600 border border-slate-200">
                      &#123;canal&#125;
                    </code>
                  </TableCell>
                  <TableCell className="text-slate-600">Nome do artista, canal ou publicador</TableCell>
                  <TableCell className="font-mono text-xs text-slate-700">Daft Punk</TableCell>
                </TableRow>
                <TableRow>
                  <TableCell>
                    <code className="rounded-xs bg-slate-100 px-1.5 py-0.5 font-mono text-xs font-semibold text-orange-600 border border-slate-200">
                      &#123;playlist&#125;
                    </code>
                  </TableCell>
                  <TableCell className="text-slate-600">Nome do álbum ou playlist de origem</TableCell>
                  <TableCell className="font-mono text-xs text-slate-700">Random Access Memories</TableCell>
                </TableRow>
              </TableBody>
            </Table>
          </div>

          <div className="flex items-center justify-between rounded-sm bg-slate-50 p-2 px-3 border border-slate-200 text-xs">
            <span className="font-semibold text-slate-600">Pré-visualização do Nome Final:</span>
            <span className="font-mono font-semibold text-emerald-700">📄 {gerarExemploNome()}</span>
          </div>
        </CardContent>
      </Card>
    </div>
  );
};
