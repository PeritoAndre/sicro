//! Número real do quadro (contado de 1, na ordem do `ffmpeg -fps_mode passthrough`) e o pts dele, pela
//! `TabelaQuadros` da Edição. Tempo de um quadro já extraído (pts·tb com 6 casas) → quadro: `quadro_exibido`,
//! com a folga de meio tick de `exibido`. Tempo do player → quadro na tela: `quadro_na_tela`, em ns sem folga.
//! O tempo do player é pts·tb (início ≠ 0 e lista de edição já estão nos pts da tabela), salvo MPEG-TS/PS.

use serde::Serialize;

use crate::edicao::modelo::Racional;
use crate::edicao::quadros::{OrigemTabela, TabelaQuadros};

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
pub struct QuadroReal {
    /// 1 = primeiro quadro decodificado.
    pub numero: u32,
    /// Na base `tb` da tabela.
    pub pts: i64,
    pub pts_s: f64,
}

/// Só a tabela do decodificador dá o número sem "≈" (a de pacotes pode interpolar ou ter quadro que não decodifica).
pub fn exata(tab: &TabelaQuadros) -> bool {
    tab.origem == OrigemTabela::Decodificador
}

/// Quadro exibido no tempo `t` (s). Antes do primeiro pts, o primeiro; depois do último, o último.
pub fn quadro_exibido(tab: &TabelaQuadros, t: f64) -> Option<QuadroReal> {
    if tab.pts.is_empty() || !t.is_finite() {
        return None;
    }
    let j = tab.exibido(t);
    Some(QuadroReal { numero: u32::try_from(j + 1).ok()?, pts: tab.pts[j], pts_s: tab.tempo(j) })
}

/// Quadro de número `numero` (de 1); None fora de 1..=n.
pub fn quadro_numero(tab: &TabelaQuadros, numero: u32) -> Option<QuadroReal> {
    let j = (numero as usize).checked_sub(1)?;
    let pts = *tab.pts.get(j)?;
    Some(QuadroReal { numero, pts, pts_s: tab.tempo(j) })
}

/// Quadro na tela do player (WebKitGTK/GStreamer) no `currentTime` `t`: maior pts com pts em ns (chão, como o
/// GStreamer converte) ≤ t em ns. Sem a folga de meio tick: depois de um passo o WebKit para 1 ns antes do pts
/// seguinte e mostra o anterior; com base grossa (AVI 1/25) meio tick é meio quadro.
pub fn quadro_na_tela(tab: &TabelaQuadros, t: f64) -> Option<QuadroReal> {
    if tab.pts.is_empty() || !t.is_finite() {
        return None;
    }
    let alvo = (t * 1e9).round() as i128;
    let ns = |p: i64| (p as i128 * tab.tb.num as i128 * 1_000_000_000).div_euclid(tab.tb.den as i128);
    let j = tab.pts.partition_point(|&p| ns(p) <= alvo).saturating_sub(1);
    Some(QuadroReal { numero: u32::try_from(j + 1).ok()?, pts: tab.pts[j], pts_s: tab.tempo(j) })
}

/// Contêineres em que o `currentTime` do WebKitGTK não é o pts do ffmpeg (MPEG-TS/PS: o GStreamer começa perto
/// do 0; medido 0,7 s num TS que começa em 3602,8 s). Neles, nenhum número de quadro.
pub fn tempo_do_player_confiavel(raw_probe_json: &str) -> bool {
    let v: serde_json::Value = serde_json::from_str(raw_probe_json).unwrap_or_default();
    let nome = v["format"]["format_name"].as_str().unwrap_or("");
    !nome.split(',').any(|n| matches!(n, "mpegts" | "mpeg" | "mpegvideo"))
}

/// Número de um quadro coletado: o que estava na tela no instante `pedido`, só quando o tempo do quadro extraído
/// cai nele (a extração por tempo erra em casos de borda, como o início de MP4 com lista de edição, e pega o
/// seguinte quando o player para 1 ns antes de um pts: aí, nenhum).
pub fn da_coleta(tab: &TabelaQuadros, pedido: f64, extraido: Option<f64>) -> Option<QuadroReal> {
    let q = quadro_na_tela(tab, pedido)?;
    (quadro_exibido(tab, extraido?)? == q).then_some(q)
}

/// `da_coleta` pela tabela do decodificador, se já estiver na memória; e a base dela.
pub fn na_coleta(sha256: &str, pedido: f64, extraido: Option<f64>) -> Option<(QuadroReal, Racional)> {
    let tab = TabelaQuadros::do_decodificador_na_memoria(sha256)?;
    da_coleta(&tab, pedido, extraido).map(|q| (q, tab.tb))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::edicao::quadros::apoio;
    use crate::video::frame_export::estimate_frame_index;

    /// Como a gravação de tela do caso de 06/11: 501 quadros a 60 q/s em 1/600, depois passos de 4/60 e 6/60 s.
    fn vfr() -> TabelaQuadros {
        let mut pts: Vec<i64> = (0..501).map(|j| j * 10).collect();
        let mut p = 5000;
        for k in 0..164 {
            p += if k % 2 == 0 { 40 } else { 60 };
            pts.push(p);
        }
        apoio::tabela((1, 600), pts)
    }

    #[test]
    fn taxa_variavel_tempo_para_quadro_e_quadro_para_pts() {
        let tab = vfr();
        let n = tab.pts.len() as u32;
        assert_eq!(n, 665);
        let s = |ticks: f64| ticks / 600.0;
        let q = |t: f64| quadro_exibido(&tab, t).unwrap();
        // antes do primeiro: o primeiro
        assert_eq!(q(-3.0), QuadroReal { numero: 1, pts: 0, pts_s: 0.0 });
        // exatamente num pts, entre dois pts, e a folga de meio tick antes do seguinte
        for j in [0usize, 1, 499, 500, 501, 502, 600, 663] {
            let (a, b) = (tab.pts[j] as f64, tab.pts[j + 1] as f64);
            let k = j as u32 + 1;
            assert_eq!(q(s(a)), QuadroReal { numero: k, pts: tab.pts[j], pts_s: s(a) }, "no pts do {k}º");
            assert_eq!(q(s((a + b) / 2.0)).numero, k, "entre o {k}º e o seguinte");
            assert_eq!((q(s(b - 0.6)).numero, q(s(b - 0.4)).numero), (k, k + 1), "meio tick antes do {}º", k + 1);
        }
        // depois do último: o último
        assert_eq!(q(1e6), QuadroReal { numero: 665, pts: tab.pts[664], pts_s: s(tab.pts[664] as f64) });
        assert_eq!(quadro_exibido(&tab, f64::NAN), None);
        assert_eq!(quadro_exibido(&apoio::tabela((1, 600), Vec::new()), 1.0), None);
        // quadro → pts: bordas e ida e volta em todos
        assert_eq!((quadro_numero(&tab, 0), quadro_numero(&tab, n + 1)), (None, None));
        assert_eq!(quadro_numero(&tab, 1), Some(QuadroReal { numero: 1, pts: 0, pts_s: 0.0 }));
        assert_eq!(quadro_numero(&tab, 501).unwrap().pts, 5000);
        assert_eq!(quadro_numero(&tab, 502).unwrap().pts, 5040);
        assert_eq!(quadro_numero(&tab, n).unwrap().pts, *tab.pts.last().unwrap());
        for k in 1..=n {
            let r = quadro_numero(&tab, k).unwrap();
            assert_eq!(quadro_exibido(&tab, r.pts_s), Some(r), "ida e volta do {k}º");
        }
        // a estimativa antiga (t × taxa média) erra longe no trecho lento
        let media = (n - 1) as f64 / s(*tab.pts.last().unwrap() as f64);
        let t = q(s(tab.pts[562] as f64) + 0.04);
        assert_eq!(t.numero, 563);
        assert!((estimate_frame_index(t.pts_s + 0.04, Some(media)).unwrap() - 563).abs() > 10);
    }

    /// Taxa constante começando em 0: no pts do quadro (e até meio quadro depois) o número novo é o antigo + 1,
    /// porque o antigo contava do 0; da metade do quadro em diante o antigo arredondava para o seguinte e os dois
    /// coincidem. Começando em t0 ≠ 0, o antigo ainda somava t0 × taxa.
    #[test]
    fn taxa_constante_antigo_mais_um_na_primeira_metade_do_quadro() {
        // (tb, passo em s, taxa) com passo exato em ticks
        let bases: &[((i64, i64), (i64, i64), f64)] =
            &[((1, 15360), (1, 30), 30.0), ((1, 12800), (1, 25), 25.0), ((1, 30000), (1001, 30000), 30000.0 / 1001.0), ((1, 600), (1, 60), 60.0)];
        for &(tb, passo, taxa) in bases {
            for inicio_s in [0.0, 10.0] {
                // com t0 × taxa fracionário o arredondamento antigo muda a cada quadro: só os inteiros
                if (inicio_s * taxa).fract() != 0.0 {
                    continue;
                }
                let inicio = (inicio_s * tb.1 as f64 / tb.0 as f64) as i64;
                let tab = apoio::tabela(tb, apoio::pts_regulares(2000, passo, tb, inicio));
                let desloc = (inicio_s * taxa).round() as i64;
                for j in 0..tab.pts.len() - 1 {
                    let (t0, d) = (tab.tempo(j), tab.duracao(j));
                    for (f, antigo) in [(0.0, j as i64), (0.25, j as i64), (0.75, j as i64 + 1)] {
                        let t = t0 + f * d;
                        let novo = quadro_exibido(&tab, t).unwrap().numero as i64;
                        assert_eq!(novo, j as i64 + 1, "tb {tb:?} início {inicio_s} quadro {j} + {f}");
                        assert_eq!(estimate_frame_index(t, Some(taxa)), Some(antigo + desloc), "antigo: tb {tb:?} início {inicio_s} quadro {j} + {f}");
                    }
                }
            }
        }
    }

    #[test]
    fn coleta_so_quando_o_extraido_e_o_exibido() {
        let tab = vfr();
        let (q513, q514) = (quadro_numero(&tab, 513).unwrap(), quadro_numero(&tab, 514).unwrap());
        let pedido = q513.pts_s + 0.01;
        // o tempo do extraído vem do ffprobe com 6 casas
        let seis = |x: f64| format!("{x:.6}").parse::<f64>().unwrap();
        assert_eq!(da_coleta(&tab, pedido, Some(seis(q513.pts_s))), Some(q513));
        assert_eq!(da_coleta(&tab, pedido, Some(q514.pts_s)), None, "extraído é outro quadro");
        assert_eq!(da_coleta(&tab, pedido, None), None);
        assert_eq!(na_coleta(&"ab".repeat(32), 1.0, Some(1.0)), None, "sem a tabela na memória");
        // player parado 1 ns antes do pts do 514º (passo do WebKit): na tela, o 513º; o extraído (514º) não é ele
        let antes = ((q514.pts_s * 1e9).round() - 1.0) / 1e9;
        assert_eq!(da_coleta(&tab, antes, Some(seis(q514.pts_s))), None);
        assert_eq!(da_coleta(&tab, antes, Some(seis(q513.pts_s))), Some(q513));
    }

    /// Medido no WebKitGTK 2.52 (GStreamer 1.28): o quadro na tela é o de maior pts em ns (chão) ≤ currentTime em
    /// ns; um passo de 1/30 s para em 0,099999999 e mostra o 3º, não o 4º (pts 0,1).
    #[test]
    fn na_tela_em_ns_sem_folga() {
        let tab = apoio::tabela((1, 15360), apoio::pts_regulares(300, (1, 30), (1, 15360), 0));
        let n = |t: f64| quadro_na_tela(&tab, t).unwrap().numero;
        assert_eq!((n(0.099999999), n(0.1), n(0.133333332), n(0.133333333)), (3, 4, 4, 5));
        assert_eq!((n(-1.0), n(1e6)), (1, 300));
        assert_eq!(quadro_na_tela(&tab, f64::NAN), None);
        // base grossa (AVI a 25 q/s em 1/25): 0,6 quadro depois do pts ainda é o mesmo (meio tick diria o seguinte)
        let avi = apoio::tabela((1, 25), (0..100).collect());
        assert_eq!((quadro_na_tela(&avi, 2.024).unwrap().numero, quadro_exibido(&avi, 2.024).unwrap().numero), (51, 52));
        // pts que não cabe em ns (1001/30000): o chão em ns iguala o currentTime truncado
        let ntsc = apoio::tabela((1, 30000), (0..100).map(|k| k * 1001).collect());
        assert_eq!((quadro_na_tela(&ntsc, 0.033366666).unwrap().numero, quadro_na_tela(&ntsc, 0.033366665).unwrap().numero), (2, 1));
        // 3 h a 1/90000 começando em 3601 s: sem estouro
        let longo = apoio::tabela((1, 90000), (0..324_000i64).map(|k| 324_090_000 + k * 3000).collect());
        let k = 300_000usize;
        let tk = longo.tempo(k);
        assert_eq!((quadro_na_tela(&longo, tk).unwrap().numero, quadro_na_tela(&longo, tk - 1e-6).unwrap().numero), (k as u32 + 1, k as u32));
    }

    #[test]
    fn mpeg_ts_e_ps_sem_numero() {
        let p = |nome: &str| format!(r#"{{"format":{{"format_name":"{nome}"}}}}"#);
        assert!(!tempo_do_player_confiavel(&p("mpegts")));
        assert!(!tempo_do_player_confiavel(&p("mpeg")));
        assert!(tempo_do_player_confiavel(&p("mov,mp4,m4a,3gp,3g2,mj2")));
        assert!(tempo_do_player_confiavel(&p("matroska,webm")));
        assert!(tempo_do_player_confiavel(""));
    }

    /// Número N = N-ésimo quadro que o `ffmpeg -fps_mode passthrough` entrega (contado pelo `select` do próprio
    /// ffmpeg), e o quadro que a coleta extrai num instante tem o número que `quadro_exibido` dá.
    #[test]
    fn com_ffmpeg_numero_igual_ao_passthrough_e_a_coleta() {
        use crate::edicao::testes::fontes::{self, Fonte};
        let Some(cap) = fontes::cap() else { return };
        for f in [Fonte::Mp4, Fonte::TaxaVariavel, Fonte::Ts5994, Fonte::Mp4ListaDeEdicao] {
            let video = fontes::gerar(f).unwrap();
            let tab = TabelaQuadros::do_decodificador(&cap, &video, &std::sync::atomic::AtomicBool::new(false), &mut |_| {}).unwrap();
            let n = tab.pts.len() as u32;
            let mut nums = vec![1, 2, n / 3, n / 2, n - 1, n];
            nums.dedup();
            let sel = nums.iter().map(|k| format!("eq(n,{})", k - 1)).collect::<Vec<_>>().join("+");
            let out = std::process::Command::new(&cap.binario)
                .args(["-hide_banner", "-nostdin", "-loglevel", "info", "-copyts", "-i"])
                .arg(&video)
                .args(["-map", "0:v:0", "-vf", &format!("select='{sel}',showinfo"), "-fps_mode", "passthrough", "-f", "null", "-"])
                .output()
                .unwrap();
            assert!(out.status.success(), "{f:?}");
            let pts: Vec<i64> = String::from_utf8_lossy(&out.stderr)
                .lines()
                .filter(|l| l.contains("pts_time:"))
                .filter_map(|l| l.split("pts:").nth(1)?.split_whitespace().next()?.parse().ok())
                .collect();
            let esperado: Vec<i64> = nums.iter().map(|&k| quadro_numero(&tab, k).unwrap().pts).collect();
            assert_eq!(pts, esperado, "{f:?} ({}): números {nums:?}", cap.versao);
            // a coleta (`extract_frame`, como `collect_video_frame` a chama) no meio de cada um
            let inicio = crate::video::probe::container_start_time(&crate::video::probe_media(&video).unwrap().raw_json);
            let pasta = tempfile::tempdir().unwrap();
            let mut sem_numero = 0;
            for &k in &nums {
                let r = quadro_numero(&tab, k).unwrap();
                let meio = r.pts_s + tab.duracao(k as usize - 1) / 2.0;
                assert_eq!(quadro_exibido(&tab, meio).unwrap().numero, k, "{f:?}: tela no meio do {k}º");
                let png = pasta.path().join(format!("{k}.png"));
                let x = crate::video::extract_frame(crate::video::ExtractFrameOptions {
                    video_path: &video,
                    timestamp_s: meio,
                    out_png: &png,
                    sidecar_json: None,
                    sidecar_extra: serde_json::Value::Null,
                    start_time_s: inicio,
                })
                .unwrap();
                let c = da_coleta(&tab, meio, x.actual_timestamp_s);
                // lista de edição: no começo a extração erra o tempo e o número não é dado
                if c.is_none() && f == Fonte::Mp4ListaDeEdicao {
                    sem_numero += 1;
                    continue;
                }
                assert_eq!(c.map(|c| c.numero), Some(k), "{f:?}: coleta no meio do {k}º");
            }
            eprintln!("{f:?} ({}): {n} quadros, início {:.3} s, números {nums:?} conferidos; coleta sem número: {sem_numero}", cap.versao, tab.tempo(0));
        }
    }
}
