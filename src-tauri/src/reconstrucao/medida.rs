//! Regras numéricas da medida lida da evidência (contrato, (d) D-V e D-C): o comprimento de uma medida do
//! croqui e a distribuição de uma medida do vídeo. Quem lê (`ponte`) e quem valida (`calculo`) usam as mesmas
//! funções. Dono: abertura.

use crate::error::Result;
use crate::models::reconstrucao::{Distribuicao, PontoPx, ProcVideo, PONTOS_CROQUI_MAX};

use super::avisos::{self, codigo};
use super::mat;

/// Φ⁻¹(0,975): meia-largura de um intervalo de 95 % de uma normal, em desvios-padrão.
pub const Z_975: f64 = 1.959_963_984_540_054;

/// Comprimento em metros da linha quebrada `pontos` (px de mundo do croqui): Σ|pᵢ₊₁ − pᵢ| / `px_por_m`,
/// somado na ordem dos pontos. Erro `origem_invalida` sem escala, com menos de 2 pontos ou acima do teto.
pub fn comprimento_croqui(pontos: &[PontoPx], px_por_m: f64) -> Result<f64> {
    if !(px_por_m.is_finite() && px_por_m > 0.0) {
        return Err(avisos::erro(codigo::ORIGEM_INVALIDA, "croqui sem escala"));
    }
    if pontos.len() < 2 || pontos.len() > PONTOS_CROQUI_MAX {
        return Err(avisos::erro(codigo::ORIGEM_INVALIDA, "pontos"));
    }
    let mut px = 0.0_f64;
    for par in pontos.windows(2) {
        let (dx, dy) = (par[1].x - par[0].x, par[1].y - par[0].y);
        px += mat::raiz(dx * dx + dy * dy);
    }
    let m = px / px_por_m;
    if m.is_finite() && m > 0.0 {
        Ok(m)
    } else {
        Err(avisos::erro(codigo::ORIGEM_INVALIDA, "comprimento"))
    }
}

/// Distribuição de uma medida do vídeo, na unidade gravada (km/h ou m). Com o intervalo de 95 % gravado: normal
/// de média `valor` e desvio `(max − min) / (2·Z_975)` (aproximação: tem o mesmo intervalo de 95 %, centrada no
/// valor em destaque). Sem intervalo: fixa.
pub fn distribuicao_do_video(p: &ProcVideo) -> Distribuicao {
    match p.intervalo {
        Some(i) if i.max > i.min => Distribuicao::Normal { media: p.valor, desvio: (i.max - i.min) / (2.0 * Z_975), min: None, max: None },
        _ => Distribuicao::Fixo { valor: p.valor },
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::models::reconstrucao::{IntervaloVideo, OrigemIntervalo, TipoMedidaVideo};
    use chrono::{TimeZone, Utc};
    use uuid::Uuid;

    fn p(x: f64, y: f64) -> PontoPx {
        PontoPx { x, y }
    }

    #[test]
    fn comprimento_da_cota_e_da_linha_quebrada() {
        // 3-4-5 a 20 px/m: 500 px = 25 m
        assert_eq!(comprimento_croqui(&[p(0.0, 0.0), p(300.0, 400.0)], 20.0).unwrap(), 25.0);
        // dois trechos: 5 m + 10 m
        assert_eq!(comprimento_croqui(&[p(0.0, 0.0), p(100.0, 0.0), p(100.0, 200.0)], 20.0).unwrap(), 15.0);
        for (pts, escala) in [
            (vec![p(0.0, 0.0), p(1.0, 0.0)], 0.0),
            (vec![p(0.0, 0.0), p(1.0, 0.0)], f64::NAN),
            (vec![p(0.0, 0.0)], 20.0),
            (vec![p(5.0, 5.0), p(5.0, 5.0)], 20.0),
        ] {
            let e = comprimento_croqui(&pts, escala).unwrap_err().to_string();
            assert!(e.contains(codigo::ORIGEM_INVALIDA), "{e}");
        }
        let muitos = vec![p(0.0, 0.0); PONTOS_CROQUI_MAX + 1];
        assert!(comprimento_croqui(&muitos, 20.0).is_err());
    }

    fn video(valor: f64, intervalo: Option<(f64, f64)>) -> ProcVideo {
        let t = Utc.with_ymd_and_hms(2026, 11, 25, 12, 0, 0).unwrap();
        ProcVideo {
            medida: TipoMedidaVideo::Velocidade,
            id: Uuid::nil(),
            media_hash: "h".into(),
            valor,
            intervalo: intervalo.map(|(min, max)| IntervaloVideo { min, max, origem: OrigemIntervalo::MonteCarlo }),
            criado_em: t,
            lido_em: t,
        }
    }

    #[test]
    fn video_com_intervalo_vira_normal_do_mesmo_intervalo() {
        let d = distribuicao_do_video(&video(68.0, Some((64.0, 72.0))));
        let Distribuicao::Normal { media, desvio, min, max } = d else { panic!("{d:?}") };
        assert_eq!((media, min, max), (68.0, None, None));
        // média ± Z_975·desvio devolve o intervalo gravado
        assert!((media - Z_975 * desvio - 64.0).abs() < 1e-12 && (media + Z_975 * desvio - 72.0).abs() < 1e-12);
        assert!((desvio - 2.040_854_3).abs() < 1e-6);
        assert_eq!(distribuicao_do_video(&video(68.0, None)), Distribuicao::Fixo { valor: 68.0 });
        // intervalo degenerado não vira normal de desvio zero
        assert_eq!(distribuicao_do_video(&video(68.0, Some((68.0, 68.0)))), Distribuicao::Fixo { valor: 68.0 });
    }

    /// Z_975 é o quantil 0,975 da normal padrão: Φ(Z_975) = 0,975 (pela `erfc` da fachada).
    #[test]
    fn z_975_confere() {
        let phi = 0.5 * mat::erfc(-Z_975 / mat::RAIZ_DE_2);
        assert!((phi - 0.975).abs() < 1e-15, "{phi}");
    }
}
