# Amphion

Aplicativo desktop para baixar áudio (e vídeo) do YouTube / YouTube Music e normalizar o volume automaticamente pelo padrão EBU R128, com fila de processamento em tempo real. Construído com **Tauri 2** (Rust) e **React** (TypeScript).

> **Sobre este projeto.** Amphion nasceu de uma necessidade pessoal — organizar e nivelar o volume da minha própria biblioteca de música baixada do YouTube — e não de uma intenção de resolver esse problema para terceiros. Ele é mantido no ritmo e escopo que fazem sentido para esse uso pessoal, não como um produto com suporte, roadmap público ou compromisso de atender pedidos de outras pessoas. Fico feliz que o código seja útil a quem mais precisar dele, mas isso é um efeito colateral, não o objetivo.

## O que ele faz

- Baixa áudio (ou vídeo) de um link único ou de uma playlist inteira do YouTube/YouTube Music, com download acelerado via múltiplas conexões (`aria2c`).
- Normaliza o volume automaticamente pelo padrão de loudness EBU R128 (`loudnorm`), ou aplica um ganho fixo manual — evita a diferença de volume entre faixas de fontes diferentes.
- Converte para MP3, M4A, FLAC, WAV ou MP4, com capa e metadados (título/artista/álbum) embutidos automaticamente.
- Processa a fila de forma incremental: dá para colar e adicionar novos links a qualquer momento, sem interromper o que já está baixando, respeitando o limite de downloads e conversões simultâneas configurado.
- Mostra o progresso real de cada etapa (baixando → convertendo/normalizando → finalizando) por item, não uma barra simulada.
- Inclui um normalizador de volume em lote independente, para nivelar arquivos de áudio que você já tem localmente (sem precisar baixar nada).

## Tecnologias

- **Tauri 2 + Rust** — backend nativo, baixo consumo de memória, sem runtime de navegador embutido pesado.
- **React 19 + TypeScript + Vite** — interface.
- **Tailwind CSS v4** — estilização.
- **yt-dlp** — extração de metadados e streams.
- **aria2c** — aceleração de download multi-conexão.
- **FFmpeg** — transcodificação, filtro de loudness (`loudnorm`) e injeção de metadados/capa.

## Estrutura do projeto

```text
amphion/
├── src-tauri/                          # Backend Rust
│   ├── binaries/                       # Binários externos (yt-dlp, ffmpeg, aria2c)
│   └── src/
│       ├── comandos/
│       │   ├── analisador_link.rs      # Analisa um link/playlist (comando `analisar_url`)
│       │   ├── gerenciador_download.rs # Fila persistente e incremental de downloads
│       │   ├── processador_audio.rs    # Conversão e normalização via FFmpeg
│       │   ├── normalizador_lote.rs    # Normalizador de volume em lote (arquivos locais)
│       │   ├── configuracoes.rs        # Persistência das preferências do usuário
│       │   └── controle_janela.rs      # Chrome nativo da janela (arraste, min/max/fechar)
│       ├── modelos/                    # Structs e enums compartilhados com o frontend
│       ├── utils/                      # Execução segura de binários, sanitização de nomes
│       └── lib.rs                      # Registro dos comandos Tauri
├── src/                                 # Frontend React + TypeScript
│   ├── componentes_ui/                 # Design system (Button, Card, Table, Select, ...)
│   ├── componentes_teste/              # Telas da aplicação (painéis, tabelas, fila)
│   ├── tipos/                          # Tipos TypeScript espelhando as structs do Rust
│   └── App.tsx
├── DESIGN.md                            # Sistema de design (tokens, componentes, regras)
├── PRODUCT.md                           # Contexto de produto (usuários, propósito, princípios)
└── package.json
```

## Executando localmente

### Pré-requisitos

1. **Node.js** 18+ e npm
2. **Rust** e Cargo (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)
3. Dependências de sistema do Tauri no Linux:
   ```bash
   sudo apt update && sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
   ```
4. Os binários `yt-dlp`, `ffmpeg` e `aria2c` (ver [Binários externos](#binários-externos)).

### Modo de desenvolvimento

```bash
npm install
npm run tauri dev
```

### Testes

```bash
cd src-tauri
cargo test
```

## Binários externos

O aplicativo depende de três binários externos — `yt-dlp`, `ffmpeg` e `aria2c` — que **não ficam versionados neste repositório**: são grandes (o `ffmpeg.exe` sozinho passa de 100 MB) e o `yt-dlp` em especial precisa ser atualizado com frequência para acompanhar mudanças no YouTube, então versionar um binário aqui só garantiria que ele ficasse desatualizado.

O aplicativo procura esses binários em `src-tauri/binaries/` e, se não encontrar, cai automaticamente para o `PATH` do sistema — então a forma mais simples é instalá-los globalmente.

### Linux

```bash
sudo apt update && sudo apt install ffmpeg aria2
sudo curl -L https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp -o /usr/local/bin/yt-dlp
sudo chmod +x /usr/local/bin/yt-dlp
```

Com isso instalado, o Amphion encontra os três binários automaticamente pelo `PATH` — não é necessário copiá-los para dentro do projeto.

### Windows (ou binários portáteis dentro do projeto em qualquer SO)

Baixe manualmente e coloque os arquivos em `src-tauri/binaries/`:

- **yt-dlp**: [github.com/yt-dlp/yt-dlp/releases/latest](https://github.com/yt-dlp/yt-dlp/releases/latest) → `yt-dlp.exe`
- **FFmpeg**: [gyan.dev/ffmpeg/builds](https://www.gyan.dev/ffmpeg/builds/) → build "essentials", extraia `ffmpeg.exe`
- **aria2c**: [github.com/aria2/aria2/releases/latest](https://github.com/aria2/aria2/releases/latest) → extraia `aria2c.exe` do `.zip` da sua plataforma

### Atualizando o yt-dlp

O YouTube muda com frequência o suficiente para que extrações comecem a falhar até uma atualização do `yt-dlp`. Se algo parar de funcionar, atualizar costuma ser o primeiro passo:

```bash
# Instalação via apt/PATH
sudo curl -L https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp -o /usr/local/bin/yt-dlp

# Binário portátil dentro do projeto
curl -L https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp -o src-tauri/binaries/yt-dlp
chmod +x src-tauri/binaries/yt-dlp
```

Opcionalmente, se o sistema tiver **Node.js** instalado e acessível no `PATH`, o yt-dlp o utiliza para decifrar assinaturas de forma mais rápida e confiável — não é obrigatório, apenas aproveitado quando disponível.
