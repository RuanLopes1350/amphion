// Módulo utilitário responsável pela varredura de diretórios e seleção de arquivos de áudio compatíveis.

use crate::modelos::{ItemAudioLote, StatusFaixaLote, EXTENSOES_AUDIO_SUPORTADAS};
use std::fs;
use std::path::{Path, PathBuf};

// Verifica se um caminho de arquivo possui extensão de áudio suportada.
//
// Parâmetros:
// - caminho: Referência para o Path do arquivo a ser verificado.
//
// Retorno:
// - true se a extensão estiver na lista EXTENSOES_AUDIO_SUPORTADAS.
pub fn arquivo_eh_audio_suportado(caminho: &Path) -> bool {
    if let Some(extensao) = caminho.extension() {
        let ext_str = extensao.to_string_lossy().to_lowercase();
        return EXTENSOES_AUDIO_SUPORTADAS.contains(&ext_str.as_str());
    }
    false
}

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

// Cria um objeto ItemAudioLote a partir de um PathBuf válido no disco.
//
// Parâmetros:
// - caminho: Caminho absoluto do arquivo no sistema de arquivos.
// - _indice: Índice sequencial de escaneamento.
//
// Retorno:
// - ItemAudioLote configurado com status Pendente e selecionado.
pub fn criar_item_audio_de_caminho(caminho: PathBuf, _indice: usize) -> Option<ItemAudioLote> {
    if !caminho.is_file() {
        return None;
    }

    let nome_arquivo = caminho
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let tamanho_bytes = fs::metadata(&caminho).map(|m| m.len()).unwrap_or(0);
    let caminho_absoluto = caminho.to_string_lossy().to_string();

    let mut hasher = DefaultHasher::new();
    caminho_absoluto.hash(&mut hasher);
    tamanho_bytes.hash(&mut hasher);
    let identificador = format!("lote_{:x}", hasher.finish());

    Some(ItemAudioLote {
        identificador,
        caminho_absoluto,
        nome_arquivo,
        tamanho_bytes,
        duracao_segundos: 0.0,
        metricas: None,
        ganho_calculado_db: None,
        risco_clipping: false,
        selecionado: true,
        status: StatusFaixaLote::Pendente,
    })
}

// Realiza a varredura recursiva ou direta de um diretório em busca de arquivos de áudio.
//
// Parâmetros:
// - caminho_diretorio: Caminho do diretório a ser varrido.
//
// Retorno:
// - Vetor de ItemAudioLote encontrados no diretório.
pub fn escanear_diretorio_audio(caminho_diretorio: &Path) -> Vec<ItemAudioLote> {
    let mut lista_itens = Vec::new();
    let mut contador = 0;

    if let Ok(entradas) = fs::read_dir(caminho_diretorio) {
        for entrada in entradas.flatten() {
            let caminho = entrada.path();
            if caminho.is_file() && arquivo_eh_audio_suportado(&caminho) {
                contador += 1;
                if let Some(item) = criar_item_audio_de_caminho(caminho, contador) {
                    lista_itens.push(item);
                }
            }
        }
    }

    // Ordena alfabeticamente pelo nome do arquivo para consistência visual
    lista_itens.sort_by(|a, b| a.nome_arquivo.to_lowercase().cmp(&b.nome_arquivo.to_lowercase()));
    lista_itens
}

// Converte uma lista de caminhos soltos em uma lista de ItemAudioLote.
//
// Parâmetros:
// - lista_caminhos: Vetor de strings com caminhos absolutos de arquivos.
//
// Retorno:
// - Vetor de ItemAudioLote válidos.
pub fn carregar_arquivos_soltos(lista_caminhos: &[String]) -> Vec<ItemAudioLote> {
    let mut lista_itens = Vec::new();
    let mut contador = 0;

    for caminho_str in lista_caminhos {
        let caminho = PathBuf::from(caminho_str);
        if caminho.is_file() && arquivo_eh_audio_suportado(&caminho) {
            contador += 1;
            if let Some(item) = criar_item_audio_de_caminho(caminho, contador) {
                lista_itens.push(item);
            }
        }
    }

    lista_itens.sort_by(|a, b| a.nome_arquivo.to_lowercase().cmp(&b.nome_arquivo.to_lowercase()));
    lista_itens
}
