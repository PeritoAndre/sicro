//! Gerador do Monte Carlo: ChaCha20 (RFC 8439) com um subfluxo por entrada. Contrato, (d) D-G. Dono: N1.
//!
//! Subfluxo de (semente, chave, item): ChaCha20 com a chave
//! `SHA-256(ROTULO ‖ 0x00 ‖ semente em 8 bytes LE ‖ chave em UTF-8 ‖ 0x00 ‖ item em 4 bytes LE)`, nonce zero e
//! contador a partir de zero. O sorteio da iteração `i` é o u64 formado pelas palavras `2i` (baixa) e `2i + 1`
//! (alta) do fluxo: a posição de cada entrada é a iteração, então mudar uma entrada não desloca as outras e
//! cenários comparados usam os mesmos sorteios. O laço sorteia em blocos (`preencher` reposiciona o fluxo uma vez
//! por bloco: reposicionar a cada sorteio custa 30 vezes mais); entrada fixa não precisa de fluxo.

use rand_chacha::rand_core::{RngCore, SeedableRng};
use rand_chacha::ChaCha20Rng;
use sha2::{Digest, Sha256};

/// Rótulo de separação de domínio da derivação do subfluxo.
pub const ROTULO_SUBFLUXO: &str = "sicro.reconstrucao.subfluxo/1";

/// 2⁻⁵².
const PASSO: f64 = 1.0 / 4_503_599_627_370_496.0;

/// Chave ChaCha20 (32 bytes) do subfluxo.
pub fn chave_do_subfluxo(semente: u64, chave: &str, item: u32) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(ROTULO_SUBFLUXO.as_bytes());
    h.update([0u8]);
    h.update(semente.to_le_bytes());
    h.update(chave.as_bytes());
    h.update([0u8]);
    h.update(item.to_le_bytes());
    h.finalize().into()
}

/// u64 → uniforme em (0, 1): `((x >> 12) + 0,5) · 2⁻⁵²`. Nunca dá 0 nem 1.
pub fn uniforme_de(x: u64) -> f64 {
    // 52 bits mais o meio: cabe nos 53 da mantissa, sem arredondar
    ((x >> 12) as f64 + 0.5) * PASSO
}

/// Fluxo de uniformes de uma entrada.
pub struct Subfluxo {
    rng: ChaCha20Rng,
}

impl Subfluxo {
    pub fn novo(semente: u64, chave: &str, item: u32) -> Self {
        Subfluxo { rng: ChaCha20Rng::from_seed(chave_do_subfluxo(semente, chave, item)) }
    }

    /// Uniformes das iterações `de..de + destino.len()`, em ordem.
    pub fn preencher(&mut self, de: u64, destino: &mut [f64]) {
        self.rng.set_word_pos(2 * u128::from(de));
        for d in destino.iter_mut() {
            *d = uniforme_de(self.rng.next_u64());
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Vetores de ouro do contrato, (d) D-G (calculados por fora, em `ferramentas/referencia-gerador.py`):
    /// (semente, chave, item, chave do subfluxo, [(sorteio, u64, bits do uniforme)]).
    type Vetor = (u64, &'static str, u32, &'static str, [(u64, u64, u64); 3]);
    const VETORES: [Vetor; 5] = [
        (
            0,
            "",
            0,
            "afffbf5457fda736475a8972e3c9c6356f98aa13e880b2623e33779eab1157fa",
            [(0, 0xe583_0b9a_bcba_aa64, 0x3fec_b061_7357_9755), (1, 0xd844_a0ba_57b5_396a, 0x3feb_0894_174a_f6a7), (199_999, 0xe4d4_e93e_c1c7_0965, 0x3fec_9a9d_27d8_38e1)],
        ),
        (
            20_261_125,
            "mu",
            0,
            "b5bc1d6b97aabb7a7e36fc77ec7410942fbe4f0789d7e52d9dbbf903fa11e9e5",
            [(0, 0x1a09_ae30_bbe1_02c8, 0x3fba_09ae_30bb_e108), (1, 0x11f8_b3cf_34d9_0c04, 0x3fb1_f8b3_cf34_d908), (199_999, 0x816a_8cb7_7969_e2a6, 0x3fe0_2d51_96ef_2d3d)],
        ),
        (
            20_261_125,
            "d",
            0,
            "e781e977d6f40387a638b36618c2778e75419a9889cea79e56da5531ec7dffb1",
            [(0, 0x6fc5_3d55_b042_cedc, 0x3fdb_f14f_556c_10b2), (1, 0xaffb_1d4f_9e09_e2e9, 0x3fe5_ff63_a9f3_c13d), (199_999, 0xebc8_fdbd_33cd_e659, 0x3fed_791f_b7a6_79bd)],
        ),
        (
            20_261_125,
            "d",
            1,
            "ac4e1666391195c3cd1ba04b7b224fdae93b59bd249fd2f0d90b57a904366ad3",
            [(0, 0x6507_aa78_e896_5cc4, 0x3fd9_41ea_9e3a_2596), (1, 0x002d_c03c_773e_b75e, 0x3f46_e01e_3b9f_5c00), (199_999, 0x3dcc_0c39_cf37_1e24, 0x3fce_e606_1ce7_9b8c)],
        ),
        (
            (1 << 53) - 1,
            "v_f",
            3,
            "deb2466eaddfbb2522a74d5dfd01567831a0559f7f794d730573c196173b31c9",
            [(0, 0xf4f6_b7c0_ea0c_d95d, 0x3fee_9ed6_f81d_419b), (1, 0xac98_ff40_f68a_dacf, 0x3fe5_931f_e81e_d15b), (199_999, 0xe2fd_b6fa_61be_4163, 0x3fec_5fb6_df4c_37c9)],
        ),
    ];

    /// Aceite 1: a chave, o u64 e os bits do uniforme dos cinco vetores, nos sorteios 0, 1 e 199 999.
    #[test]
    fn vetores_de_ouro() {
        for (semente, chave, item, hex, sorteios) in VETORES {
            let k = chave_do_subfluxo(semente, chave, item);
            let obtido: String = k.iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(obtido, hex, "chave de ({semente}, {chave:?}, {item})");
            let mut cru = ChaCha20Rng::from_seed(k);
            let mut fluxo = Subfluxo::novo(semente, chave, item);
            for (i, x, bits) in sorteios {
                // o u64 do sorteio i: palavras 2i (baixa) e 2i + 1 (alta)
                cru.set_word_pos(2 * u128::from(i));
                let (baixa, alta) = (cru.next_u32(), cru.next_u32());
                assert_eq!(u64::from(baixa) | (u64::from(alta) << 32), x, "u64 do sorteio {i} de ({semente}, {chave:?}, {item})");
                assert_eq!(uniforme_de(x).to_bits(), bits, "uniforme de {x:#018x}");
                let mut u = [0.0];
                fluxo.preencher(i, &mut u);
                assert_eq!(u[0].to_bits(), bits, "sorteio {i} de ({semente}, {chave:?}, {item}): {:#018x}", u[0].to_bits());
            }
        }
    }

    /// Aceite 1: os extremos do uniforme; nunca 0 nem 1, e o passo é 2⁻⁵².
    #[test]
    fn uniforme_fica_dentro_de_zero_e_um() {
        let menor: f64 = 1.0 / 9_007_199_254_740_992.0; // 2⁻⁵³
        assert_eq!(uniforme_de(0).to_bits(), menor.to_bits());
        assert_eq!(uniforme_de(u64::MAX).to_bits(), (1.0 - menor).to_bits());
        assert!(uniforme_de(0) > 0.0 && uniforme_de(u64::MAX) < 1.0);
        // os 12 bits baixos não entram; o 13º muda o uniforme em 2⁻⁵²
        assert_eq!(uniforme_de(0xfff), uniforme_de(0));
        assert_eq!(uniforme_de(0x1000) - uniforme_de(0), PASSO);
        assert_eq!(uniforme_de(1 << 63), 0.5 + menor);
    }

    /// Aceite 1: `preencher` em blocos de qualquer tamanho dá o mesmo que sortear um a um.
    #[test]
    fn preencher_em_blocos_e_igual_a_um_a_um() {
        const N: usize = 5000;
        let mut fluxo = Subfluxo::novo(20_261_125, "mu", 0);
        let mut um_a_um = vec![0.0; N];
        for (i, u) in um_a_um.iter_mut().enumerate() {
            fluxo.preencher(i as u64, core::slice::from_mut(u));
        }
        assert_eq!((um_a_um[0].to_bits(), um_a_um[1].to_bits()), (0x3fba_09ae_30bb_e108, 0x3fb1_f8b3_cf34_d908));
        // 8 sorteios por bloco do ChaCha, 32 por carga do `rand_chacha`: tamanhos que cruzam as duas fronteiras
        for bloco in [1usize, 2, 7, 8, 31, 32, 33, 100, 1024, 4096, N] {
            let mut outro = Subfluxo::novo(20_261_125, "mu", 0);
            let mut em_blocos = vec![0.0; N];
            for (b, pedaco) in em_blocos.chunks_mut(bloco).enumerate() {
                outro.preencher((b * bloco) as u64, pedaco);
            }
            assert!(em_blocos.iter().zip(&um_a_um).all(|(a, b)| a.to_bits() == b.to_bits()), "bloco de {bloco}");
        }
        // fora de ordem e com sobreposição também: a posição é a iteração
        let mut pedaco = [0.0; 10];
        fluxo.preencher(4000, &mut pedaco);
        fluxo.preencher(123, &mut pedaco);
        assert!(pedaco.iter().zip(&um_a_um[123..133]).all(|(a, b)| a.to_bits() == b.to_bits()));
        fluxo.preencher(199_999, &mut pedaco[..1]);
        assert_eq!(pedaco[0].to_bits(), 0x3fe0_2d51_96ef_2d3d);
        // subfluxos diferentes não repetem
        let mut d = [0.0; 4];
        Subfluxo::novo(20_261_125, "d", 0).preencher(0, &mut d);
        assert!(d.iter().zip(&um_a_um[..4]).all(|(a, b)| a != b));
    }
}
