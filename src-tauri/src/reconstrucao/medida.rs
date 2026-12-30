//! Regras numéricas da medida lida da evidência (contrato, (d) D-V e D-C): a distância de uma medida do croqui
//! (o traçado, ou o traçado menos o entre-eixos) e a distribuição de uma medida do vídeo. Quem lê (`ponte`) e quem
//! valida (`calculo`) usam as mesmas funções. Dono: abertura.

use crate::error::Result;
use crate::models::reconstrucao::{
    Distribuicao, LeituraCroqui, MedidaCroqui, PontoPx, ProcCroqui, ProcVideo, TipoObjetoCroqui, ENTRE_EIXOS_PADRAO_M, PONTOS_CROQUI_MAX,
};

use super::avisos::{self, codigo};
use super::mat;

/// Φ⁻¹(0,975): meia-largura de um intervalo de 95 % de uma normal, em desvios-padrão. Constante fixada: nunca
/// trocar por `distribuicao::phi_inv(0.975)` (o AS241 em f64 dá 2 ulp abaixo).
pub const Z_975: f64 = 1.959_963_984_540_054;

/// Assimetria do intervalo gravado do vídeo em torno do valor acima da qual sai o aviso pericial
/// `video_assimetrica`. Limiar de projeto, sem fonte na literatura.
pub const ASSIMETRIA_VIDEO_MAX: f64 = 0.25;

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

/// O traçado e a distância que vale para a conta, em metros.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DistanciaCroqui {
    pub tracado_m: f64,
    pub distancia_m: f64,
}

/// A distância de uma medida do croqui. `pontos` é sempre o traçado inteiro; o desconto é uma subtração só,
/// nesta ordem: `tracado − entre_eixos`. Sem o teto de 45 % que o Inspector do croqui aplica: abaixo de 5,78 m
/// o número do Inspector difere. Erro `origem_invalida`: `marcas` fora de 1, 2 e 4 ou em objeto que não é
/// vestígio; desconto em medida que não é marca de 4 rodas; entre-eixos não finito, ≤ 0 ou ≥ traçado; `padrao`
/// com entre-eixos diferente de `ENTRE_EIXOS_PADRAO_M`.
pub fn distancia_do_croqui(pontos: &[PontoPx], px_por_m: f64, tipo: TipoObjetoCroqui, marcas: Option<u32>, medida: &MedidaCroqui) -> Result<DistanciaCroqui> {
    let tracado_m = comprimento_croqui(pontos, px_por_m)?;
    if let Some(n) = marcas {
        if tipo != TipoObjetoCroqui::Vestigio || !matches!(n, 1 | 2 | 4) {
            return Err(avisos::erro(codigo::ORIGEM_INVALIDA, "marcas"));
        }
    }
    let distancia_m = match *medida {
        MedidaCroqui::Tracado => tracado_m,
        MedidaCroqui::Corda | MedidaCroqui::Flecha => {
            if tipo != TipoObjetoCroqui::Vestigio || marcas.is_some() {
                return Err(avisos::erro(codigo::ORIGEM_INVALIDA, "corda e flecha só em vestígio sem marcas"));
            }
            if *medida == MedidaCroqui::Corda {
                corda_px(pontos)? / px_por_m
            } else {
                corda_e_flecha_px(pontos)?.1 / px_por_m
            }
        }
        MedidaCroqui::Descontado { entre_eixos_m: e, padrao } => {
            if marcas != Some(4) {
                return Err(avisos::erro(codigo::ORIGEM_INVALIDA, "desconto sem marca de 4 rodas"));
            }
            if !(e.is_finite() && e > 0.0 && e < tracado_m) {
                return Err(avisos::erro(codigo::ORIGEM_INVALIDA, "entre-eixos"));
            }
            if padrao && e != ENTRE_EIXOS_PADRAO_M {
                return Err(avisos::erro(codigo::ORIGEM_INVALIDA, "entre-eixos padrão"));
            }
            tracado_m - e
        }
    };
    Ok(DistanciaCroqui { tracado_m, distancia_m })
}

/// F4: a corda do traçado, em px (|p_último − p_0|); erro `origem_invalida: corda` sem pontas distintas.
pub fn corda_px(pontos: &[PontoPx]) -> Result<f64> {
    let (Some(a), Some(b)) = (pontos.first(), pontos.last()) else { return Err(avisos::erro(codigo::ORIGEM_INVALIDA, "corda")) };
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let corda = mat::raiz(dx * dx + dy * dy);
    if !(corda.is_finite() && corda > 0.0) || pontos.len() > PONTOS_CROQUI_MAX {
        return Err(avisos::erro(codigo::ORIGEM_INVALIDA, "corda"));
    }
    Ok(corda)
}

/// F4 (contrato-f4, (e)): corda e flecha de um traçado, em px. Corda = |p_último − p_0|. Flecha = distância, na
/// perpendicular à corda, do meio da corda ao ponto em que o traçado cruza a mediatriz da corda (interpolado no
/// segmento que a cruza). Só soma, produto e `raiz`. Erro `origem_invalida` (detalhe "corda" ou "flecha"): pontas
/// iguais, menos de 3 pontos, traçado que não cruza a mediatriz ou a cruza mais de uma vez, flecha nula.
pub fn corda_e_flecha_px(pontos: &[PontoPx]) -> Result<(f64, f64)> {
    let corda = corda_px(pontos)?;
    let (a, b) = (pontos[0], pontos[pontos.len() - 1]);
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    if pontos.len() < 3 {
        return Err(avisos::erro(codigo::ORIGEM_INVALIDA, "flecha"));
    }
    let (ux, uy) = (dx / corda, dy / corda);
    let (mx, my) = ((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    // posição ao longo da corda, a partir do meio (a mediatriz é o zero)
    let ao_longo = |p: &PontoPx| (p.x - mx) * ux + (p.y - my) * uy;
    let mut achada: Option<f64> = None;
    for par in pontos.windows(2) {
        let (s0, s1) = (ao_longo(&par[0]), ao_longo(&par[1]));
        // cruza no segmento [s0, s1) — o ponto exatamente no zero conta uma vez, no segmento que começa nele
        let cruza = (s0 <= 0.0 && s1 > 0.0) || (s0 >= 0.0 && s1 < 0.0);
        if !cruza {
            continue;
        }
        if achada.is_some() {
            return Err(avisos::erro(codigo::ORIGEM_INVALIDA, "flecha"));
        }
        let t = s0 / (s0 - s1);
        let (x, y) = (par[0].x + t * (par[1].x - par[0].x), par[0].y + t * (par[1].y - par[0].y));
        let lado = (x - mx) * uy - (y - my) * ux;
        achada = Some(if lado < 0.0 { -lado } else { lado });
    }
    match achada {
        Some(f) if f.is_finite() && f > 0.0 => Ok((corda, f)),
        _ => Err(avisos::erro(codigo::ORIGEM_INVALIDA, "flecha")),
    }
}

/// A distância do que o leitor do croqui mandou.
pub fn distancia_da_leitura(l: &LeituraCroqui) -> Result<DistanciaCroqui> {
    distancia_do_croqui(&l.pontos, l.px_por_m, l.objeto_tipo, l.marcas, &l.medida)
}

/// A distância refeita da cópia gravada (quem valida compara com `tracado_m` e com o centro da distribuição).
pub fn distancia_da_copia(c: &ProcCroqui) -> Result<DistanciaCroqui> {
    distancia_do_croqui(&c.pontos, c.px_por_m, c.objeto_tipo, c.marcas, &c.medida)
}

/// O intervalo de 95 % gravado com a medida do vídeo, se serve de incerteza: finito, `min < max` e
/// `min ≤ valor ≤ max`. Valor fora do próprio intervalo: a medida entra sem intervalo (fixa, aviso `sem_incerteza`).
pub fn intervalo_util(p: &ProcVideo) -> Option<(f64, f64)> {
    let i = p.intervalo?;
    let ok = i.min.is_finite() && i.max.is_finite() && p.valor.is_finite() && i.min < i.max && i.min <= p.valor && p.valor <= i.max;
    ok.then_some((i.min, i.max))
}

/// Distribuição de uma medida do vídeo, na unidade gravada (km/h ou m). Com intervalo útil: normal de média
/// `valor` e desvio `(max − min) / (2·Z_975)` (aproximação: a mesma largura de 95 %, centrada no valor em
/// destaque). Sem ele: fixa.
pub fn distribuicao_do_video(p: &ProcVideo) -> Distribuicao {
    match intervalo_util(p) {
        Some((min, max)) => Distribuicao::Normal { media: p.valor, desvio: (max - min) / (2.0 * Z_975), min: None, max: None },
        None => Distribuicao::Fixo { valor: p.valor },
    }
}

/// Assimetria do intervalo útil em torno do valor: `|valor − (min + max)/2| / ((max − min)/2)`, de 0 (valor no
/// meio) a 1 (valor numa ponta). `None` sem intervalo útil.
pub fn assimetria_do_video(p: &ProcVideo) -> Option<f64> {
    let (min, max) = intervalo_util(p)?;
    let d = p.valor - (min + max) / 2.0;
    Some(if d < 0.0 { -d } else { d } / ((max - min) / 2.0))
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

    const V: TipoObjetoCroqui = TipoObjetoCroqui::Vestigio;

    fn descontado(e: f64, padrao: bool) -> MedidaCroqui {
        MedidaCroqui::Descontado { entre_eixos_m: e, padrao }
    }

    /// Decisão de projeto (Q4): 22,6 m de traçado com 2,6 m de entre-eixos dão 20 m; o desconto é feito uma vez.
    #[test]
    fn marca_de_4_rodas_pelo_tracado_ou_descontada() {
        // 452 px a 20 px/m = 22,6 m
        let pts = [p(100.0, 200.0), p(552.0, 200.0)];
        let t = distancia_do_croqui(&pts, 20.0, V, Some(4), &MedidaCroqui::Tracado).unwrap();
        assert_eq!((t.tracado_m, t.distancia_m), (22.6, 22.6));
        let d = distancia_do_croqui(&pts, 20.0, V, Some(4), &descontado(ENTRE_EIXOS_PADRAO_M, true)).unwrap();
        assert_eq!(d.tracado_m, 22.6);
        // uma subtração, nesta ordem (os bits são os de 22,6 − 2,6)
        assert_eq!(d.distancia_m.to_bits(), (22.6_f64 - 2.6).to_bits());
        assert!((d.distancia_m - 20.0).abs() < 1e-14);
        // o traçado superestima a distância em 13 % e a velocidade em 6,3 % (conta de conferência)
        assert!((t.distancia_m / d.distancia_m - 1.13).abs() < 1e-12);
        assert!(((t.distancia_m / d.distancia_m).sqrt() - 1.063).abs() < 5e-4);
        // entre-eixos informado pelo perito
        let i = distancia_do_croqui(&pts, 20.0, V, Some(4), &descontado(2.45, false)).unwrap();
        assert_eq!(i.distancia_m.to_bits(), (22.6_f64 - 2.45).to_bits());
        // a leitura e a cópia passam pela mesma função
        let l = LeituraCroqui {
            croqui_id: Uuid::nil(),
            objeto_id: "o".into(),
            objeto_rotulo: "F1".into(),
            objeto_tipo: V,
            pontos: pts.to_vec(),
            px_por_m: 20.0,
            marcas: Some(4),
            medida: descontado(2.6, true),
        };
        assert_eq!(distancia_da_leitura(&l).unwrap(), d);
    }

    /// Sem o teto de 45 % do Inspector do croqui: marca de 5 m com 2,6 m de entre-eixos dá 2,4 m (o Inspector
    /// mostra 5 − 0,45·5 = 2,75 m).
    #[test]
    fn desconto_puro_sem_o_teto_do_inspector() {
        let pts = [p(0.0, 0.0), p(100.0, 0.0)];
        let d = distancia_do_croqui(&pts, 20.0, V, Some(4), &descontado(2.6, true)).unwrap();
        assert_eq!((d.tracado_m, d.distancia_m), (5.0, 5.0 - 2.6));
    }

    #[test]
    fn desconto_recusado() {
        let pts = [p(0.0, 0.0), p(100.0, 0.0)]; // 5 m
        let recusa = |tipo, marcas, medida: MedidaCroqui, detalhe: &str| {
            let e = distancia_do_croqui(&pts, 20.0, tipo, marcas, &medida).unwrap_err().to_string();
            assert_eq!(e, format!("validation error: origem_invalida: {detalhe}"));
        };
        // entre-eixos igual ou maior que o traçado, zero, negativo, não finito
        for e in [5.0, 5.1, 0.0, -1.0, f64::NAN, f64::INFINITY] {
            recusa(V, Some(4), descontado(e, false), "entre-eixos");
        }
        // desconto só em marca de 4 rodas
        recusa(V, Some(2), descontado(2.6, true), "desconto sem marca de 4 rodas");
        recusa(V, None, descontado(2.6, true), "desconto sem marca de 4 rodas");
        recusa(TipoObjetoCroqui::Cota, None, descontado(2.6, true), "desconto sem marca de 4 rodas");
        // "padrão" com outro número
        recusa(V, Some(4), descontado(2.5, true), "entre-eixos padrão");
        // marcas: só 1, 2 ou 4, e só em vestígio
        recusa(V, Some(3), MedidaCroqui::Tracado, "marcas");
        recusa(TipoObjetoCroqui::Linha, Some(4), MedidaCroqui::Tracado, "marcas");
        // cota e linha pelo traçado passam
        assert_eq!(distancia_do_croqui(&pts, 20.0, TipoObjetoCroqui::Cota, None, &MedidaCroqui::Tracado).unwrap().distancia_m, 5.0);
    }

    /// F4: corda e flecha de um arco de círculo amostrado (R = 100 m, corda 20 m: flecha = 100 − √(100² − 10²))
    /// e da Bézier do Croqui (a flecha é o `bend`: o ponto do meio da curva fica a `bend` da corda).
    #[test]
    fn corda_e_flecha_do_tracado() {
        let r = 100.0_f64;
        let meia = 10.0_f64;
        let flecha = r - (r * r - meia * meia).sqrt();
        // 41 pontos de -10 a 10 m em x, sobre o arco de centro (0, -(r - flecha)), a 20 px/m
        let pts: Vec<PontoPx> = (0..=40)
            .map(|i| {
                let x = -meia + f64::from(i) * 0.5;
                p(x * 20.0, ((r * r - x * x).sqrt() - (r - flecha)) * 20.0)
            })
            .collect();
        let c = distancia_do_croqui(&pts, 20.0, V, None, &MedidaCroqui::Corda).unwrap();
        assert!((c.distancia_m - 20.0).abs() < 1e-12, "{c:?}");
        let f = distancia_do_croqui(&pts, 20.0, V, None, &MedidaCroqui::Flecha).unwrap();
        // o ponto do meio (x = 0) está na lista: a flecha é a do arco
        assert!((f.distancia_m - flecha).abs() < 1e-12, "{f:?} {flecha}");
        assert_eq!(f.tracado_m, c.tracado_m);
        // a Bézier quadrática do Croqui (traceGeom): controle a 2·bend do meio da corda; com n par, o ponto do meio
        // é t = 1/2, a `bend` da corda; a corda inclinada não muda nada
        let bend = 1.5_f64;
        let (p0, p1) = ((0.0_f64, 0.0_f64), (300.0_f64, 400.0_f64)); // corda 500 px
        let (nx, ny) = (-0.8_f64, 0.6_f64);
        let ctl = (150.0 + nx * 2.0 * bend * 20.0, 200.0 + ny * 2.0 * bend * 20.0);
        let bez: Vec<PontoPx> = (0..=400)
            .map(|i| {
                let t = f64::from(i) / 400.0;
                let u = 1.0 - t;
                p(u * u * p0.0 + 2.0 * u * t * ctl.0 + t * t * p1.0, u * u * p0.1 + 2.0 * u * t * ctl.1 + t * t * p1.1)
            })
            .collect();
        let c = distancia_do_croqui(&bez, 20.0, V, None, &MedidaCroqui::Corda).unwrap();
        let f = distancia_do_croqui(&bez, 20.0, V, None, &MedidaCroqui::Flecha).unwrap();
        assert!((c.distancia_m - 25.0).abs() < 1e-12 && (f.distancia_m - bend).abs() < 1e-9, "{c:?} {f:?}");
        // CONTRATO: crítica F4: com n ímpar o meio cai entre dois pontos e a interpolação linear fica abaixo do `bend`
        // por bend/n² (a Bézier é uma parábola na direção da corda); o `traceGeom` em px usa
        // n = max(24, min(400, ⌈4·C_px⌉)), então n = 400 (par, exato) para corda de 100 px ou mais
        let amostra = |n: u32, ctl: (f64, f64), p1: (f64, f64)| -> Vec<PontoPx> {
            (0..=n)
                .map(|i| {
                    let t = f64::from(i) / f64::from(n);
                    let u = 1.0 - t;
                    p(2.0 * u * t * ctl.0 + t * t * p1.0, 2.0 * u * t * ctl.1 + t * t * p1.1)
                })
                .collect()
        };
        for n in [25_u32, 99, 399] {
            let f = distancia_do_croqui(&amostra(n, ctl, p1), 20.0, V, None, &MedidaCroqui::Flecha).unwrap().distancia_m;
            let erro = bend / f64::from(n * n);
            assert!((bend - f - erro).abs() < 1e-9, "n {n}: {f} {erro}");
        }
        let n_do_croqui = |c_px: f64| (4.0 * c_px).ceil().clamp(24.0, 400.0) as u32;
        assert_eq!((n_do_croqui(99.8), n_do_croqui(500.0), n_do_croqui(6.1)), (400, 400, 25));
    }

    #[test]
    fn corda_e_flecha_recusadas() {
        let arco = [p(0.0, 0.0), p(100.0, 20.0), p(200.0, 0.0)];
        let recusa = |pts: &[PontoPx], tipo, marcas, medida: MedidaCroqui, detalhe: &str| {
            let e = distancia_do_croqui(pts, 20.0, tipo, marcas, &medida).unwrap_err().to_string();
            assert_eq!(e, format!("validation error: origem_invalida: {detalhe}"));
        };
        let so = "corda e flecha só em vestígio sem marcas";
        recusa(&arco, TipoObjetoCroqui::Cota, None, MedidaCroqui::Corda, so);
        recusa(&arco, TipoObjetoCroqui::Linha, None, MedidaCroqui::Flecha, so);
        recusa(&arco, V, Some(2), MedidaCroqui::Flecha, so);
        // reta: flecha nula; dois pontos: sem flecha; pontas iguais: sem corda
        recusa(&[p(0.0, 0.0), p(100.0, 0.0), p(200.0, 0.0)], V, None, MedidaCroqui::Flecha, "flecha");
        recusa(&[p(0.0, 0.0), p(200.0, 0.0)], V, None, MedidaCroqui::Flecha, "flecha");
        recusa(&[p(0.0, 0.0), p(100.0, 50.0), p(0.0, 0.0)], V, None, MedidaCroqui::Corda, "corda");
        // em S: cruza a mediatriz três vezes
        recusa(&[p(0.0, 0.0), p(120.0, 10.0), p(80.0, -10.0), p(130.0, 0.0), p(200.0, 0.0)], V, None, MedidaCroqui::Flecha, "flecha");
        // corda de dois pontos passa
        assert_eq!(distancia_do_croqui(&[p(0.0, 0.0), p(200.0, 0.0)], 20.0, V, None, &MedidaCroqui::Corda).unwrap().distancia_m, 10.0);
        // flecha do arco de três pontos: 20 px a 20 px/m
        assert_eq!(distancia_do_croqui(&arco, 20.0, V, None, &MedidaCroqui::Flecha).unwrap().distancia_m, 1.0);
    }

    fn video(valor: f64, intervalo: Option<(f64, f64)>) -> ProcVideo {
        let t = Utc.with_ymd_and_hms(2026, 11, 25, 12, 0, 0).unwrap();
        ProcVideo {
            medida: TipoMedidaVideo::Velocidade,
            id: Uuid::nil(),
            media_hash: "h".into(),
            valor,
            intervalo: intervalo.map(|(min, max)| IntervaloVideo { min, max, origem: OrigemIntervalo::MonteCarlo }),
            ressalvas: vec![],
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

    /// Valor fora do próprio intervalo: a medida entra sem intervalo (não se inventa incerteza em torno dele).
    #[test]
    fn video_com_valor_fora_do_intervalo_fica_fixo() {
        for (valor, i) in [(73.0, (60.0, 70.0)), (59.9, (60.0, 70.0)), (68.0, (72.0, 64.0)), (68.0, (f64::NAN, 72.0)), (68.0, (64.0, f64::INFINITY))] {
            let v = video(valor, Some(i));
            assert_eq!(intervalo_util(&v), None, "{valor} {i:?}");
            assert_eq!(distribuicao_do_video(&v), Distribuicao::Fixo { valor });
            assert_eq!(assimetria_do_video(&v), None);
        }
        // nas pontas ainda é útil
        assert_eq!(intervalo_util(&video(60.0, Some((60.0, 70.0)))), Some((60.0, 70.0)));
        assert_eq!(intervalo_util(&video(70.0, Some((60.0, 70.0)))), Some((60.0, 70.0)));
    }

    #[test]
    fn assimetria_do_intervalo_do_video() {
        assert_eq!(assimetria_do_video(&video(68.0, Some((64.0, 72.0)))), Some(0.0));
        assert_eq!(assimetria_do_video(&video(68.0, None)), None);
        // 68 em [60; 70]: centro 65, meia-largura 5 → 0,6; a conta usa 68 ± 5 = [63; 73]
        assert_eq!(assimetria_do_video(&video(68.0, Some((60.0, 70.0)))), Some(0.6));
        // 68 em [62; 71]: 1,5 / 4,5
        assert!((assimetria_do_video(&video(68.0, Some((62.0, 71.0)))).unwrap() - 1.0 / 3.0).abs() < 1e-15);
        assert_eq!(assimetria_do_video(&video(60.0, Some((60.0, 70.0)))), Some(1.0));
        // limiar: 66 em [60; 70] dá 0,2 (abaixo); 66,5 dá 0,3 (acima)
        assert!(assimetria_do_video(&video(66.0, Some((60.0, 70.0)))).unwrap() < ASSIMETRIA_VIDEO_MAX);
        assert!(assimetria_do_video(&video(66.5, Some((60.0, 70.0)))).unwrap() > ASSIMETRIA_VIDEO_MAX);
    }

    /// Z_975 é o quantil 0,975 da normal padrão: Φ(Z_975) = 0,975 (pela `erfc` da fachada).
    #[test]
    fn z_975_confere() {
        let phi = 0.5 * mat::erfc(-Z_975 / mat::RAIZ_DE_2);
        assert!((phi - 0.975).abs() < 1e-15, "{phi}");
        assert_eq!(Z_975.to_bits(), 0x3fff_5c03_31ee_ff84);
    }
}
