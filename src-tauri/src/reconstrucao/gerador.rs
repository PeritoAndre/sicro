//! Gerador do Monte Carlo: ChaCha20 (RFC 8439) com um subfluxo por entrada. Contrato, (d) D-G. Dono: N1.
//!
//! Subfluxo de (semente, chave, item): ChaCha20 com a chave
//! `SHA-256(ROTULO ‖ 0x00 ‖ semente em 8 bytes LE ‖ chave em UTF-8 ‖ 0x00 ‖ item em 4 bytes LE)`, nonce zero e
//! contador a partir de zero. O sorteio da iteração `i` é o u64 formado pelas palavras `2i` (baixa) e `2i + 1`
//! (alta) do fluxo: a posição de cada entrada é a iteração, então mudar uma entrada não desloca as outras e
//! cenários comparados usam os mesmos sorteios. O laço sorteia em blocos (`preencher` reposiciona o fluxo uma vez
//! por bloco: reposicionar a cada sorteio custa 30 vezes mais); entrada fixa não precisa de fluxo.

/// Rótulo de separação de domínio da derivação do subfluxo.
pub const ROTULO_SUBFLUXO: &str = "sicro.reconstrucao.subfluxo/1";

/// Chave ChaCha20 (32 bytes) do subfluxo.
pub fn chave_do_subfluxo(_semente: u64, _chave: &str, _item: u32) -> [u8; 32] {
    todo!("fecho F0: N1 (gerador::chave_do_subfluxo)")
}

/// u64 → uniforme em (0, 1): `((x >> 12) + 0,5) · 2⁻⁵²`. Nunca dá 0 nem 1.
pub fn uniforme_de(_x: u64) -> f64 {
    todo!("fecho F0: N1 (gerador::uniforme_de)")
}

/// Fluxo de uniformes de uma entrada.
pub struct Subfluxo {
    #[allow(dead_code)]
    rng: rand_chacha::ChaCha20Rng,
}

impl Subfluxo {
    pub fn novo(_semente: u64, _chave: &str, _item: u32) -> Self {
        todo!("fecho F0: N1 (Subfluxo::novo)")
    }

    /// Uniformes das iterações `de..de + destino.len()`, em ordem.
    pub fn preencher(&mut self, _de: u64, _destino: &mut [f64]) {
        todo!("fecho F0: N1 (Subfluxo::preencher)")
    }
}
