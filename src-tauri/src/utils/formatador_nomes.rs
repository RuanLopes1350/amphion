// Módulo responsável pela formatação de nomes de arquivos e sanitização de texto.
// Evita erros de gravação em disco ao remover caracteres inválidos para sistemas de arquivos (Windows/Linux/macOS).

// Função que remove caracteres inválidos para nomes de arquivos em qualquer sistema operacional.
// Caracteres proibidos comuns: / \ : * ? " < > | e caracteres de controle (0 a 31).
//
// Parâmetros:
// - texto_bruto: O texto original (ex: título de um vídeo do YouTube).
//
// Retorno:
// - String limpa e segura para ser usada como nome de arquivo no disco.
pub fn sanitizar_nome_arquivo(texto_bruto: &str) -> String {
    // Lista de caracteres estritamente proibidos em nomes de arquivos
    let caracteres_proibidos = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

    // Filtra os caracteres mantendo apenas aqueles que são seguros
    let texto_limpo: String = texto_bruto
        .chars()
        .map(|caractere| {
            // Se for um caractere proibido ou caractere de controle ASCII, substitui por um espaço ou remove
            if caracteres_proibidos.contains(&caractere) || (caractere as u32) < 32 {
                '_'
            } else {
                caractere
            }
        })
        .collect();

    // Remove espaços extras no início e no final, e evita que o nome termine com ponto (problemático no Windows)
    let texto_aparado = texto_limpo.trim().trim_end_matches('.');

    // Se o texto resultante estiver vazio, retorna um nome padrão seguro
    if texto_aparado.is_empty() {
        String::from("arquivo_sem_nome")
    } else {
        texto_aparado.to_string()
    }
}

// Formata um índice numérico adicionando zeros à esquerda de acordo com o total de itens.
// Exemplo: Se total for 25 e o índice for 3, retorna "03". Se total for 150 e índice 3, retorna "003".
//
// Parâmetros:
// - indice: Posição do item (1-indexado).
// - total_itens: Quantidade total de itens na lista para calcular a quantidade de dígitos necessária.
//
// Retorno:
// - String formatada com zero à esquerda (ex: "01", "005").
pub fn formatar_indice_com_zeros(indice: usize, total_itens: usize) -> String {
    // Determina a quantidade de dígitos necessária baseando-se no total de itens (mínimo 2 dígitos)
    let quantidade_digitos = total_itens.to_string().len().max(2);
    format!("{:0>largura$}", indice, largura = quantidade_digitos)
}

// Aplica a máscara/template de nome de arquivo fornecida pelo usuário, substituindo as variáveis disponíveis.
//
// Variáveis suportadas no template:
// - `{indice}`: Número da faixa na playlist com zeros à esquerda (ex: "01").
// - `{titulo}`: Título da faixa sanitizado.
// - `{canal}`: Nome do canal/artista sanitizado.
// - `{playlist}`: Nome da playlist sanitizado (ou vazio se não fizer parte de playlist).
//
// Parâmetros:
// - template: A máscara de formato (ex: "{indice} - {canal} - {titulo}").
// - indice: Posição opcional do item na playlist.
// - total_itens: Quantidade total de itens para calcular a largura de zeros.
// - titulo: Título original da mídia.
// - canal: Nome do autor/canal.
// - nome_playlist: Nome opcional da playlist.
//
// Retorno:
// - String com o nome final seguro do arquivo (sem extensão).
pub fn aplicar_template_nome(
    template: &str,
    indice: Option<usize>,
    total_itens: usize,
    titulo: &str,
    canal: &str,
    nome_playlist: Option<&str>,
) -> String {
    // 1. Sanitiza cada um dos componentes textuais individualmente
    let titulo_sanitizado = sanitizar_nome_arquivo(titulo);
    let canal_sanitizado = sanitizar_nome_arquivo(canal);
    let playlist_sanitizada = nome_playlist
        .map(sanitizar_nome_arquivo)
        .unwrap_or_default();

    // 2. Formata o índice caso exista
    let indice_formatado = indice
        .map(|i| formatar_indice_com_zeros(i, total_itens))
        .unwrap_or_else(|| String::from("01"));

    // 3. Realiza as substituições no template
    let mut resultado = template.to_string();
    resultado = resultado.replace("{indice}", &indice_formatado);
    resultado = resultado.replace("{titulo}", &titulo_sanitizado);
    resultado = resultado.replace("{canal}", &canal_sanitizado);
    resultado = resultado.replace("{playlist}", &playlist_sanitizada);

    // 4. Executa uma sanitização final em todo o resultado para garantir que o próprio template não introduza caracteres inválidos
    sanitizar_nome_arquivo(&resultado)
}

#[cfg(test)]
mod testes {
    use super::*;

    // Testa a sanitização de caracteres proibidos em nomes de arquivos
    #[test]
    fn testar_sanitizacao_caracteres_proibidos() {
        let nome_ruim = "Vídeo: com / barras \\ e * asteriscos? \"aspas\" <menor> >maior< |pipe|";
        let nome_limpo = sanitizar_nome_arquivo(nome_ruim);
        assert!(!nome_limpo.contains(':'));
        assert!(!nome_limpo.contains('/'));
        assert!(!nome_limpo.contains('\\'));
        assert!(!nome_limpo.contains('*'));
        assert!(!nome_limpo.contains('?'));
    }

    // Testa a formatação de índice com zeros à esquerda
    #[test]
    fn testar_formatacao_indice() {
        assert_eq!(formatar_indice_com_zeros(5, 10), "05");
        assert_eq!(formatar_indice_com_zeros(5, 100), "005");
        assert_eq!(formatar_indice_com_zeros(12, 100), "012");
    }

    // Testa a aplicação completa de template
    #[test]
    fn testar_aplicacao_template() {
        let resultado = aplicar_template_nome(
            "{indice} - {canal} - {titulo}",
            Some(1),
            20,
            "Música Legal: Ao Vivo",
            "Banda Teste",
            None,
        );
        assert_eq!(resultado, "01 - Banda Teste - Música Legal_ Ao Vivo");
    }
}
