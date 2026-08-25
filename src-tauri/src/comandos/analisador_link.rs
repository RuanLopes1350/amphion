// Módulo responsável pela análise e extração de metadados de links do YouTube e YouTube Music de forma 100% assíncrona e não-bloqueante.

use crate::modelos::{InformacaoLink, ItemMidia};
use crate::utils::{executar_comando_sincrono, TipoBinario};
use serde_json::Value;

// Extrai a melhor URL de miniatura (thumbnail) de um objeto JSON de vídeo retornado pelo yt-dlp.
fn extrair_url_miniatura(dados_json: &Value) -> String {
    // 1. Tenta pegar diretamente pelo campo simples "thumbnail"
    if let Some(url) = dados_json.get("thumbnail").and_then(|v| v.as_str()) {
        return url.to_string();
    }

    // 2. Se não existir, tenta pegar o último item da lista "thumbnails" (maior resolução)
    if let Some(thumbnails) = dados_json.get("thumbnails").and_then(|v| v.as_array()) {
        if let Some(ultimo) = thumbnails.last() {
            if let Some(url) = ultimo.get("url").and_then(|v| v.as_str()) {
                return url.to_string();
            }
        }
    }

    String::new()
}

// Converte um nó JSON de um vídeo individual na nossa struct tipada ItemMidia.
fn converter_json_para_item_midia(
    dados_item: &Value,
    indice_opcional: Option<usize>,
    nome_playlist: Option<&str>,
) -> ItemMidia {
    let identificador = dados_item
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("desconhecido")
        .to_string();

    let titulo_original = dados_item
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("Sem título")
        .to_string();

    let nome_canal = dados_item
        .get("channel")
        .or_else(|| dados_item.get("uploader"))
        .and_then(|v| v.as_str())
        .unwrap_or("Canal desconhecido")
        .to_string();

    let duracao_segundos = dados_item
        .get("duration")
        .and_then(|v| v.as_f64())
        .map(|d| d.round() as u64)
        .unwrap_or(0);

    let url_miniatura = extrair_url_miniatura(dados_item);

    let url_original = dados_item
        .get("webpage_url")
        .or_else(|| dados_item.get("original_url"))
        .or_else(|| dados_item.get("url"))
        .and_then(|v| v.as_str())
        .map(|u| {
            if !u.starts_with("http") {
                format!("https://www.youtube.com/watch?v={}", u)
            } else {
                u.to_string()
            }
        })
        .unwrap_or_else(|| format!("https://www.youtube.com/watch?v={}", identificador));

    ItemMidia {
        identificador,
        titulo_original,
        nome_canal,
        duracao_segundos,
        url_miniatura,
        url_original,
        selecionado_para_download: true,
        indice_na_playlist: indice_opcional,
        nome_playlist: nome_playlist.map(|s| s.to_string()),
    }
}

// Execução interna síncrona da extração via yt-dlp para ser rodada dentro do spawn_blocking
//
// Nota de performance: sem `--extractor-args`, o yt-dlp escolhe o player client automaticamente
// (frequentemente "visionos") e sempre resolve os manifests HLS/DASH do vídeo, mesmo que aqui só
// precisemos de título/canal/duração/capa — a etapa de download resolve os formatos de novo, do
// zero, quando o item realmente é baixado. Medido empiricamente (5 repetições, mesmo vídeo): sem
// esses argumentos o tempo variou de ~4s a mais de 40s (a etapa "Downloading m3u8 information" é
// a fonte da variação); com `player_client=android,web` (mesmo client já usado no download, mais
// prático e previsível que o padrão) e `skip=hls,dash` (pula a resolução de formatos, desnecessária
// aqui), as 5 repetições ficaram consistentes em ~3.5-4.1s, sem nenhum outlier.
//
// Segunda causa de lentidão encontrada, separada da primeira: o yt-dlp não define um
// `--socket-timeout` próprio, então usa o default alto do urllib3 (~20s). Quando uma requisição
// HTTP trava silenciosamente (comum em conexões instáveis ou sob rate-limiting do YouTube), ele
// espera o timeout inteiro antes de retentar — com o retry automático (padrão 10 tentativas), isso
// facilmente produz esperas de 20-44s observadas em teste. Reduzir para 10s não faz o yt-dlp
// desistir mais cedo (ele já tenta de novo automaticamente), só faz cada tentativa travada custar
// bem menos: em 10 repetições com socket-timeout=10 o pior caso caiu de 44s para ~14s.
fn executar_analise_interna(url_aparada: String) -> Result<InformacaoLink, String> {
    let argumentos = [
        "--flat-playlist",
        "--dump-single-json",
        "--no-warnings",
        "--extractor-args",
        "youtube:player_client=android,web;skip=hls,dash",
        // Habilita Node.js para decifrar assinaturas quando disponível no sistema — não falha nem
        // atrasa nada quando ausente, o yt-dlp simplesmente ignora e segue sem ele.
        "--js-runtimes",
        "node",
        "--socket-timeout",
        "10",
        &url_aparada,
    ];

    // Executa o binário yt-dlp
    let saida_stdout = executar_comando_sincrono(TipoBinario::YtDlp, &argumentos)?;

    // Faz o parse da saída de texto para árvore JSON
    let raiz_json: Value = serde_json::from_str(&saida_stdout).map_err(|erro| {
        format!(
            "Erro ao interpretar a resposta JSON do yt-dlp: {}. Saída recebida: {}",
            erro, saida_stdout
        )
    })?;

    // Verifica se a resposta representa uma playlist ou um vídeo avulso
    let tipo_objeto = raiz_json.get("_type").and_then(|v| v.as_str());

    if tipo_objeto == Some("playlist") {
        let titulo_playlist = raiz_json
            .get("title")
            .and_then(|v| v.as_str())
            .map(|t| t.to_string());

        let entradas = raiz_json
            .get("entries")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut lista_itens: Vec<ItemMidia> = Vec::with_capacity(entradas.len());

        for (posicao, entrada) in entradas.iter().enumerate() {
            if entrada.is_null() {
                continue;
            }
            let item = converter_json_para_item_midia(
                entrada,
                Some(posicao + 1),
                titulo_playlist.as_deref(),
            );
            lista_itens.push(item);
        }

        let total = lista_itens.len();

        Ok(InformacaoLink {
            eh_playlist: true,
            titulo_playlist,
            total_itens: total,
            itens: lista_itens,
        })
    } else {
        let item_unico = converter_json_para_item_midia(&raiz_json, None, None);

        Ok(InformacaoLink {
            eh_playlist: false,
            titulo_playlist: None,
            total_itens: 1,
            itens: vec![item_unico],
        })
    }
}

// Comando Tauri: Analisa uma URL de forma assíncrona, rodando em thread pool separada sem travar a interface gráfica.
//
// Parâmetros:
// - url: Endereço web do vídeo ou playlist no YouTube / YouTube Music.
//
// Retorno:
// - Ok(InformacaoLink): Objeto estruturado com a lista de faixas e metadados.
// - Err(String): Mensagem de erro descritiva em português em caso de falha.
#[tauri::command]
pub async fn analisar_url(url: String) -> Result<InformacaoLink, String> {
    let url_aparada = url.trim().to_string();

    if url_aparada.is_empty() {
        return Err(String::from("A URL fornecida não pode estar vazia."));
    }

    if !url_aparada.starts_with("http://") && !url_aparada.starts_with("https://") {
        return Err(String::from("A URL deve iniciar com http:// ou https://"));
    }

    // Executa em thread dedicada usando tokio spawn_blocking para liberar 100% a thread da UI
    tokio::task::spawn_blocking(move || executar_analise_interna(url_aparada))
        .await
        .map_err(|erro| format!("Falha na execução assíncrona da análise: {}", erro))?
}
