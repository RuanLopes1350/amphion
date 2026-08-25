---
name: Amphion
description: Downloader e normalizador de áudio do YouTube, desktop cross-platform (Linux/Windows)
colors:
  charcoal-base: "#17181c"
  gunmetal-panel: "#1c1e23"
  hairline-border: "#2a2d35"
  hairline-strong: "#3a3e48"
  ink-muted: "#868a93"
  ink-secondary: "#adb0b7"
  putty-body: "#bdb9ac"
  bone-primary: "#ece8dd"
  safety-orange: "#ff6a1a"
  led-success: "#5fc276"
  led-danger: "#ff5f56"
  led-warning: "#ffb703"
  ink-on-accent: "#1a0f06"
typography:
  ui:
    fontFamily: "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"
    fontSize: "13px"
    fontWeight: 500
    lineHeight: "normal"
  meta:
    fontFamily: "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"
    fontSize: "11px"
    fontWeight: 500
    lineHeight: "normal"
  data:
    fontFamily: "ui-monospace, 'SF Mono', 'Cascadia Code', 'JetBrains Mono', Consolas, monospace"
    fontSize: "10px"
    fontWeight: 600
    letterSpacing: "0.05em"
rounded:
  sm: "2px"
  full: "9999px"
spacing:
  sm: "8px"
  md: "12px"
components:
  button-primary:
    backgroundColor: "{colors.safety-orange}"
    textColor: "#1a0f06"
    rounded: "{rounded.sm}"
    padding: "6px 12px"
  card:
    backgroundColor: "{colors.gunmetal-panel}"
    textColor: "{colors.bone-primary}"
    rounded: "{rounded.sm}"
---

# Design System: Amphion

## Overview

**Creative North Star: "The Bench Instrument"**

Amphion existia com a linguagem de um dashboard SaaS: cards brancos flutuando sobre cinza claro, badges em pílula, sombras suaves. O usuário pediu explicitamente o oposto — algo que "pareça desktop de verdade", não um web app. A identidade escolhida trata a interface como o painel de um instrumento de bancada (mixer de áudio, hardware de criador, macropad) — gunmetal e chassi escuro, legendas gravadas em mono maiúsculo, um único acento laranja de segurança reservado para a ação que importa. Cross-platform por decisão de produto (Linux e Windows igualmente importantes), então a linguagem evita idiomas específicos de um SO (nem GNOME/Adwaita puro, nem Fluent/WinUI puro) e se apoia em fontes de sistema nativas — cada plataforma renderiza sua própria fonte real, o que é, paradoxalmente, a forma mais honesta de parecer nativo em ambas.

Rejeições visuais confirmadas pelo usuário: cards brancos flutuando sobre fundo cinza; badges/pílulas muito arredondadas; excesso de whitespace / baixa densidade de informação.

**Key Characteristics:**
- Painéis planos com divisores de 1px (hairline), nunca cards flutuantes com sombra
- Um único acento de cor (laranja), reservado para ação primária, seleção ativa e indicadores "ao vivo"
- Tipografia mono maiúscula com tracking para toda legenda técnica/dado (badges, cabeçalhos de tabela, status)
- Densidade alta: paddings e alturas de controle reduzidos em relação ao dashboard anterior
- Chrome de janela nativo (barra de arraste + botões min/max/fechar customizados) tratado como módulo isolado, nunca misturado com a navegação de conteúdo

## Colors

Paleta restrita (Restrained): neutros gunmetal/charcoal/bone/putty carregam quase toda a superfície; um único acento satura o resto.

### Primary
- **Safety Orange** (`#ff6a1a`): a única cor de acento do sistema. Usada em: botão de ação primária, ícone/rótulo do item de navegação ativo, foco de input/select, contador de fila ativo, texto de estado "em andamento". Nunca decorativa.

### Neutral
- **Charcoal Base** (`#17181c`): fundo mais profundo do app — a "tela" atrás do chassi (área de conteúdo principal, trilhos de progress bar e inputs recuados).
- **Gunmetal Panel** (`#1c1e23`): superfície elevada — sidebar, barra superior, barra de status, cards, cabeçalho de tabela. Um degrau acima do Charcoal Base.
- **Hairline Border** (`#2a2d35`): divisor padrão entre painéis e linhas de tabela.
- **Hairline Strong** (`#3a3e48`): borda de controles de formulário (input, select).
- **Ink Muted** (`#868a93`): texto apagado / placeholder — mínimo 4.5:1 sobre Charcoal/Gunmetal.
- **Ink Secondary** (`#adb0b7`): texto secundário.
- **Putty Body** (`#bdb9ac`): texto de corpo padrão.
- **Bone Primary** (`#ece8dd`): títulos e texto primário — o tom mais claro do sistema.
- **Ink on Accent** (`#1a0f06`): texto quase-preto usado exclusivamente sobre preenchimento sólido de acento (botão/badge laranja, vermelho ou verde) — nunca como cor de superfície.

### Named Rules
**The One Accent Rule.** Laranja aparece em no máximo um elemento por decisão do usuário numa tela — o botão primário OU o item de navegação ativo OU o campo em foco. Nunca dois ao mesmo tempo competindo por atenção, nunca como decoração de fundo.

**The Tinted-Dark Badge Rule.** Estados semânticos (sucesso/erro/aviso) usam fundo escuro tingido na cor (não pastel claro) com texto vívido da própria família — nunca a mesma dupla clara usada em temas light.

## Typography

**UI Font:** fonte de sistema nativa (`-apple-system, "Segoe UI", Roboto, ...`) — cada SO renderiza sua própria fonte real.
**Data/Label Font:** stack monoespaçada nativa (`ui-monospace, "SF Mono", Consolas, ...`).

**Character:** a fonte de sistema carrega toda prosa e controle (sem par display/body — desnecessário em produto Operate); mono maiúsculo com tracking é reservado estritamente para dado técnico e legenda curta ("legenda de tecla gravada"), nunca para frases longas.

### Hierarchy
- **Title** (semibold, 13px, leading-none): títulos de card/seção.
- **Body** (regular/medium, 13px): texto de input, rótulos de formulário.
- **Meta** (medium, 11px): descrições de card, texto secundário de tabela/linha, contexto auxiliar.
- **Label/Data** (semibold, 9–10px, uppercase, tracking-wide, mono): badges, cabeçalhos de tabela, rótulos do stepper de pipeline, barra de status.

### Named Rules
**The Short-Tag Mono Rule.** Mono maiúsculo é para tags curtas e dados (percentuais, contagens, unidades como LUFS/dBTP). Uma frase completa nunca vai dentro de um Badge — vira um bloco de alerta em caixa normal.

## Layout

Shell de app desktop: barra de chrome de janela (topo, ~32px, só drag + min/max/fechar) → corpo em duas colunas (sidebar de navegação fixa de 176px + conteúdo principal rolável) → barra de status fixa no rodapé (~24px, leitura agregada ao vivo da fila). Conteúdo interno usa `space-y-3` / `gap-2` a `gap-3` — densidade de ferramenta, não respiro de marketing. Grids responsivos (`grid-cols-1` → `sm:grid-cols-3` etc.) em painéis de configuração.

## Elevation & Depth

Sem sombras. Profundidade vem inteiramente de camadas tonais (Charcoal → Gunmetal → hover) e divisores de 1px. Painéis nunca "flutuam" sobre o fundo — encostam uns nos outros.

### Named Rules
**The Flat-By-Default Rule.** Nenhum componente base usa `box-shadow`. Estado ativo/hover se comunica por mudança de tom de fundo ou cor de texto, nunca por elevação simulada.

## Shapes

Raio de canto mínimo e uniforme (`rounded-sm`, ~2px) em cards, botões, inputs, badges e linhas de tabela — nunca `rounded-full`/pílula em controles interativos (reservado apenas a indicadores circulares funcionais, como os nós do stepper de pipeline, que representam estado real, não decoração). Bordas são sempre 1px na cor Hairline.

## Components

### Buttons
- **Shape:** `rounded-sm` (2px), altura 32px (padrão) / 28px (sm).
- **Primary:** fundo Safety Orange sólido, texto quase-preto (`#1a0f06`) para contraste máximo; hover/active via `brightness-110`/`brightness-90` (nunca troca de matiz).
- **Secundário/Contorno/Fantasma:** fundo/borda em tons de Hairline, texto Putty/Bone.
- **Estado ativo (pressionado):** `translate-y-px` — resposta tátil de "tecla".

### Badges
- **Style:** `rounded-sm`, fundo transparente ou tingido-escuro por variante, texto mono maiúsculo com tracking, 10px.
- **Regra:** apenas tags curtas (contagens, status de uma palavra); nunca frases.

### Cards / Containers
- **Corner Style:** `rounded-sm`.
- **Background:** Gunmetal Panel.
- **Shadow Strategy:** nenhuma (ver Elevation & Depth).
- **Border:** 1px Hairline Border.
- **Internal Padding:** 12px (`p-3`), cabeçalho `p-3 pb-2`.

### Inputs / Fields
- **Style:** fundo Charcoal Base (mais recuado que o painel ao redor — "poço"), borda Hairline Strong, `rounded-sm`.
- **Focus:** anel + borda Safety Orange.
- **Disabled:** opacidade reduzida, cursor `not-allowed`.

### Navigation (Sidebar)
- Lista vertical densa, ícone + rótulo, `rounded-sm` por item.
- **Ativo:** fundo levemente elevado (Hairline Border) + ícone/rótulo Safety Orange — nunca uma borda colorida lateral.
- **Hover (inativo):** fundo Hairline Border a 60% de opacidade.

### Pipeline Stepper (componente de assinatura)
Três nós circulares conectados por uma linha, representando as fases reais do processamento (Baixando → Convertendo → Finalizando). Cada nó reflete estado genuíno vindo do backend (não decorativo): pendente (contorno neutro), ativo (laranja + spinner + percentual real), concluído (verde sólido + check), erro (vermelho + alerta). Rótulos em mono maiúsculo 9px sob cada nó.

## Do's and Don'ts

### Do:
- **Do** usar tons de Charcoal/Gunmetal para toda superfície neutra; nunca branco puro.
- **Do** reservar laranja para exatamente uma coisa por tela: ação primária, seleção ativa, ou foco.
- **Do** usar mono maiúsculo com tracking para dado/rótulo curto (badges, cabeçalhos de tabela, stepper).
- **Do** manter o chrome de janela (`BarraSuperior`) isolado da navegação de conteúdo (`BarraLateral`) — são responsabilidades diferentes.
- **Do** verificar contraste ≥4.5:1 ao introduzir qualquer novo par texto/fundo tingido (os tons -50/-100 desta paleta são escuros, não claros).

### Don't:
- **Don't** usar `rounded-full`/pílula em botões ou badges — reservado a indicadores circulares de estado real.
- **Don't** usar `box-shadow` em cards ou painéis — a profundidade vem de camadas tonais, não de sombra.
- **Don't** colocar uma frase completa dentro de um `Badge` — vira um bloco de alerta em caixa normal.
- **Don't** usar `bg-white`/`text-white` para superfícies — `white` é reservado a texto sobre preenchimento sólido de acento (laranja/vermelho/verde).
- **Don't** inventar um segundo acento de cor. Um só, sempre.
