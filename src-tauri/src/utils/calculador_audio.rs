// Módulo que implementa as regras e fórmulas matemáticas de cálculo de ganho de áudio,
// verificação de risco de saturação digital (clipping) e homogenização de volume em modo álbum.

use crate::modelos::MetricasAcusticas;

// Calcula o ajuste de ganho em decibéis necessário para alcançar o volume alvo.
//
// Parâmetros:
// - volume_atual_lufs: Volume integrado medido da faixa em LUFS.
// - volume_alvo_lufs: Volume desejado pelo usuário em LUFS (ex: -14.0 LUFS).
//
// Retorno:
// - Ganho em decibéis (positivo para amplificação, negativo para atenuação).
pub fn calcular_ganho_decibeis(volume_atual_lufs: f32, volume_alvo_lufs: f32) -> f32 {
    volume_alvo_lufs - volume_atual_lufs
}

// Verifica se o ganho aplicado causará saturação do sinal (clipping digital).
//
// Parâmetros:
// - pico_atual_dbtp: Pico máximo real medido em dBTP.
// - ganho_aplicado_db: Ganho calculado a ser inserido.
// - margem_seguranca_dbtp: Limiar de segurança contra clipping (padrão recomendado: -0.5 dBTP).
//
// Retorno:
// - true se o pico previsto ultrapassar a margem de segurança.
pub fn verificar_risco_clipping(
    pico_atual_dbtp: f32,
    ganho_aplicado_db: f32,
    margem_seguranca_dbtp: f32,
) -> bool {
    let pico_previsto = pico_atual_dbtp + ganho_aplicado_db;
    pico_previsto > margem_seguranca_dbtp
}

// Calcula o ganho unificado para todas as faixas no modo álbum (preservando dinâmica entre faixas).
//
// Parâmetros:
// - lista_metricas: Vetor contendo as métricas acústicas de todas as faixas do álbum.
// - volume_alvo_lufs: Volume de referência desejado.
//
// Retorno:
// - Valor único de ganho em dB a ser aplicado igualmente a todas as faixas.
pub fn calcular_ganho_modo_album(
    lista_metricas: &[MetricasAcusticas],
    volume_alvo_lufs: f32,
) -> f32 {
    if lista_metricas.is_empty() {
        return 0.0;
    }
    // Calcula a média aritmética simples do volume integrado das faixas do lote
    let soma_lufs: f32 = lista_metricas.iter().map(|m| m.volume_integrado_lufs).sum();
    let media_lufs = soma_lufs / (lista_metricas.len() as f32);
    volume_alvo_lufs - media_lufs
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn testar_calculo_ganho_decibeis() {
        let volume_atual = -21.4;
        let volume_alvo = -14.0;
        let ganho = calcular_ganho_decibeis(volume_atual, volume_alvo);
        assert!((ganho - 7.4).abs() < 0.001);

        let volume_alto = -10.0;
        let ganho_atenuacao = calcular_ganho_decibeis(volume_alto, volume_alvo);
        assert!((ganho_atenuacao - (-4.0)).abs() < 0.001);
    }

    #[test]
    fn testar_verificacao_clipping() {
        let pico_atual = -3.0;
        let ganho = 4.0;
        // Pico previsto = 1.0 dBTP (> -0.5 dBTP) -> Risco de clipping
        assert!(verificar_risco_clipping(pico_atual, ganho, -0.5));

        let ganho_seguro = 1.0;
        // Pico previsto = -2.0 dBTP (< -0.5 dBTP) -> Seguro
        assert!(!verificar_risco_clipping(pico_atual, ganho_seguro, -0.5));
    }

    #[test]
    fn testar_calculo_modo_album() {
        let faixa1 = MetricasAcusticas {
            volume_integrado_lufs: -18.0,
            ..Default::default()
        };
        let faixa2 = MetricasAcusticas {
            volume_integrado_lufs: -14.0,
            ..Default::default()
        };
        // Média = -16.0 LUFS. Para atingir -14.0 LUFS, ganho = +2.0 dB
        let ganho_album = calcular_ganho_modo_album(&[faixa1, faixa2], -14.0);
        assert!((ganho_album - 2.0).abs() < 0.001);
    }
}
