//! Testes do pacote N1 (motor de incerteza) que não cabem no arquivo de cada peça: modelos de teste, exemplos do
//! JCGM 101, teste de ouro. Aqui a conferência por fora pode usar as funções do `std` (a regra da fachada vale
//! para o motor, não para quem o confere). Dono: N1.
//!
//! Os modelos dos testes de ouro usam só a fachada `mat`: têm de dar os mesmos bits no Windows (L8).

use std::sync::atomic::{AtomicUsize, Ordering};

use sha2::{Digest, Sha256};

use crate::error::SicroError;
use crate::models::reconstrucao::{
    Aviso, DescricaoEntrada, DescricaoModelo, DescricaoSaida, Distribuicao, Dominio, EstadoVirada, Grandeza, IncertezaEsperada, NaturezaSaida,
    Operador, PapelSaida, PassoMemoria, TipoConclusao, TipoProcedencia, Unidade, CLASSES_HISTOGRAMA, N_MAX, N_MIN, N_PADRAO,
};

use super::avisos::{codigo, falha};
use super::gerador::Subfluxo;
use super::medida::Z_975;
use super::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use super::montecarlo::{self, simular, simular_em_blocos};
use super::motor::{resolver, Bruto, CondicaoSi, EntradaMotor, Fonte, GumBruto, Pedido, Problema};
use super::{distribuicao, estatistica, gum, mat, virada};

// ---------------------------------------------------------------- modelos de teste

type Conta = fn(&[f64], &mut [f64]) -> Result<(), Falha>;

/// Modelo de papel: nomes das entradas e das saídas e a conta. `chamadas` conta as avaliações.
struct ModeloDeTeste {
    id: &'static str,
    entradas: &'static [&'static str],
    saidas: &'static [&'static str],
    conta: Conta,
    chamadas: AtomicUsize,
}

impl ModeloDeTeste {
    const fn novo(id: &'static str, entradas: &'static [&'static str], saidas: &'static [&'static str], conta: Conta) -> Self {
        ModeloDeTeste { id, entradas, saidas, conta, chamadas: AtomicUsize::new(0) }
    }
}

const LIVRE: Dominio = Dominio { min: -1e9, max: 1e9, min_aberto: false, max_aberto: false };

impl Modelo for ModeloDeTeste {
    fn descricao(&self) -> DescricaoModelo {
        DescricaoModelo {
            id: self.id.into(),
            versao: 1,
            pergunta: "velocidade".into(),
            titulo: self.id.into(),
            formula: String::new(),
            formula_typst: String::new(),
            entradas: self
                .entradas
                .iter()
                .map(|c| DescricaoEntrada {
                    chave: c.to_string(),
                    simbolo: c.to_string(),
                    rotulo: c.to_string(),
                    grandeza: Grandeza::Coeficiente,
                    unidades: vec![Unidade::Adim],
                    dominio: LIVRE,
                    padrao: None,
                    biblioteca: vec![],
                    procedencias: vec![TipoProcedencia::Informado],
                    incerteza_esperada: IncertezaEsperada::Nunca,
                    premissa: None,
                    grupo: None,
                })
                .collect(),
            grupos: vec![],
            saidas: self
                .saidas
                .iter()
                .map(|c| DescricaoSaida {
                    chave: c.to_string(),
                    simbolo: c.to_string(),
                    rotulo: c.to_string(),
                    grandeza: Grandeza::Coeficiente,
                    unidade: Unidade::Adim,
                    papel: PapelSaida::Principal,
                    natureza: NaturezaSaida::Estimativa,
                    frase: String::new(),
                    grupo: None,
                })
                .collect(),
            referencias: vec![],
            conclusao: TipoConclusao::ValorComIntervalo,
        }
    }

    fn avaliar(&self, _forma: &Forma, x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
        self.chamadas.fetch_add(1, Ordering::Relaxed);
        (self.conta)(x, y)
    }

    fn memoria(&self, _forma: &Forma, _x: &[f64], _casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        Ok(vec![])
    }

    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        vec![]
    }
}

fn soma(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    let mut s = 0.0;
    for v in x {
        s += v;
    }
    y[0] = s;
    Ok(())
}

fn linear(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    y[0] = 2.0 * x[0] - 3.0 * x[1] + 0.5 * x[2];
    Ok(())
}

fn produto(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    y[0] = x[0] * x[1];
    y[1] = x[0] + x[1];
    Ok(())
}

fn identidade(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    y.copy_from_slice(x);
    Ok(())
}

fn quadrado(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    y[0] = x[0] * x[0];
    Ok(())
}

/// v = √(2·g·d·μ), sem rampa nem velocidade final; f = μ.
fn frenagem_simples(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    y[0] = mat::raiz(2.0 * 9.81 * x[0] * x[1]);
    y[1] = x[1];
    Ok(())
}

/// Falha quando a entrada 0 fica abaixo da entrada 1 (o limiar).
fn com_limiar(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    if x[0] < x[1] {
        return Err(Falha(falha::ARRASTO_NAO_POSITIVO));
    }
    y[0] = x[0];
    Ok(())
}

/// Três motivos de falha: a entrada `x` sai do domínio (quem acusa é o motor), `w` pequeno falha no modelo e
/// `z` pequeno dá raiz de negativo (saída não finita).
fn tres_falhas(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    if x[1] < 0.005 {
        return Err(Falha(falha::ARRASTO_NAO_POSITIVO));
    }
    y[0] = x[0] + x[1];
    y[1] = (x[2] - 0.002).sqrt();
    Ok(())
}

fn cinco(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    for (k, v) in y.iter_mut().enumerate() {
        *v = x[0] + k as f64;
    }
    Ok(())
}

/// Não monótona: raízes em 3 e em 7.
fn parabola(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    y[0] = (x[0] - 3.0) * (x[0] - 7.0);
    Ok(())
}

/// Troca de sinal sem raiz: polo em 0,5, com o modelo falhando em volta dele.
fn polo(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    if (x[0] - 0.5).abs() < 0.1 {
        return Err(Falha(falha::ARRASTO_NAO_POSITIVO));
    }
    y[0] = 1.0 / (x[0] - 0.5);
    Ok(())
}

fn passa(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    y[0] = x[0];
    y[1] = x[0] + x[1];
    Ok(())
}

fn esquece(_x: &[f64], _y: &mut [f64]) -> Result<(), Falha> {
    Ok(())
}

fn fora_da_lista(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    if x[0] < 0.01 {
        return Err(Falha("quase_colinear"));
    }
    if x[0] > 0.99 {
        return Err(Falha(falha::ARRASTO_NAO_POSITIVO));
    }
    y[0] = x[0];
    Ok(())
}

/// Teste de ouro: v = √(v_f² + 2·g·d·μ), f = μ. Entradas d, μ, v_f. Só fachada.
fn ouro(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    let f = x[1];
    y[0] = mat::raiz(x[2] * x[2] + 2.0 * 9.81 * x[0] * f);
    y[1] = f;
    Ok(())
}

/// Teste de ouro encadeado: f = μ·cos θ + sen θ; v = √(v_f² + 2·g·d·f). Entradas d, μ, θ, v_f. Só fachada.
fn ouro_em_rampa(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    let f = x[1] * mat::cos(x[2]) + mat::sen(x[2]);
    if f <= 0.0 {
        return Err(Falha(falha::ARRASTO_NAO_POSITIVO));
    }
    y[0] = mat::raiz(x[3] * x[3] + 2.0 * 9.81 * x[0] * f);
    y[1] = f;
    Ok(())
}

/// Terceiro teste de ouro: f = μ·η·cos θ + sen θ; v = √(v_f² + 2·g·d·f). Entradas d, μ, η, θ, v_f. Só fachada.
fn ouro_completo(x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
    let f = x[1] * x[2] * mat::cos(x[3]) + mat::sen(x[3]);
    if f <= 0.0 {
        return Err(Falha(falha::ARRASTO_NAO_POSITIVO));
    }
    y[0] = mat::raiz(x[4] * x[4] + 2.0 * 9.81 * x[0] * f);
    y[1] = f;
    Ok(())
}

static SOMA4: ModeloDeTeste = ModeloDeTeste::novo("soma4", &["x1", "x2", "x3", "x4"], &["y"], soma);
static LINEAR: ModeloDeTeste = ModeloDeTeste::novo("linear", &["x1", "x2", "x3"], &["y"], linear);
static PRODUTO: ModeloDeTeste = ModeloDeTeste::novo("produto", &["x1", "x2"], &["p", "s"], produto);
static TRES: ModeloDeTeste = ModeloDeTeste::novo("tres", &["a", "b", "c"], &["a", "b", "c"], identidade);
static DOIS: ModeloDeTeste = ModeloDeTeste::novo("dois", &["a", "c"], &["a", "c"], identidade);
static UM: ModeloDeTeste = ModeloDeTeste::novo("um", &["x"], &["y"], identidade);
static CONTADO: ModeloDeTeste = ModeloDeTeste::novo("contado", &["x"], &["y"], identidade);
static QUADRADO: ModeloDeTeste = ModeloDeTeste::novo("quadrado", &["x"], &["y"], quadrado);
static FRENAGEM: ModeloDeTeste = ModeloDeTeste::novo("frenagem_simples", &["d", "mu"], &["v", "f"], frenagem_simples);
static LIMIAR: ModeloDeTeste = ModeloDeTeste::novo("limiar", &["x", "limiar"], &["y"], com_limiar);
static FALHAS3: ModeloDeTeste = ModeloDeTeste::novo("falhas3", &["x", "w", "z"], &["s", "r"], tres_falhas);
static CINCO: ModeloDeTeste = ModeloDeTeste::novo("cinco", &["x"], &["y0", "y1", "y2", "y3", "y4"], cinco);
static PARABOLA: ModeloDeTeste = ModeloDeTeste::novo("parabola", &["x"], &["y"], parabola);
static POLO: ModeloDeTeste = ModeloDeTeste::novo("polo", &["x"], &["y"], polo);
static PASSA: ModeloDeTeste = ModeloDeTeste::novo("passa", &["a", "b"], &["a", "s"], passa);
static ESQUECE: ModeloDeTeste = ModeloDeTeste::novo("esquece", &["x"], &["y"], esquece);
static FORA_DA_LISTA: ModeloDeTeste = ModeloDeTeste::novo("fora_da_lista", &["x"], &["y"], fora_da_lista);
static OURO: ModeloDeTeste = ModeloDeTeste::novo("ouro", &["d", "mu", "v_f"], &["v", "f"], ouro);
static OURO_EM_RAMPA: ModeloDeTeste = ModeloDeTeste::novo("ouro_em_rampa", &["d", "mu", "theta", "v_f"], &["v", "f"], ouro_em_rampa);
static OURO_COMPLETO: ModeloDeTeste = ModeloDeTeste::novo("ouro_completo", &["d", "mu", "eta", "theta", "v_f"], &["v", "f"], ouro_completo);

// ---------------------------------------------------------------- ajudantes

type Entrada = (Unidade, Fonte, Dominio);

fn problema(modelo: &'static ModeloDeTeste, semente: u64, entradas: Vec<Entrada>) -> Problema {
    assert_eq!(entradas.len(), modelo.entradas.len(), "{}", modelo.id);
    Problema {
        modelo,
        forma: Forma::nova(&modelo.descricao(), &[]).unwrap(),
        entradas: modelo
            .entradas
            .iter()
            .zip(entradas)
            .map(|(chave, (unidade, fonte, dominio))| EntradaMotor { chave: chave.to_string(), item: 0, unidade, fonte, dominio })
            .collect(),
        semente,
    }
}

fn dominio(min: f64, max: f64) -> Dominio {
    Dominio { min, max, min_aberto: false, max_aberto: false }
}

fn aberto_embaixo(min: f64, max: f64) -> Dominio {
    Dominio { min, max, min_aberto: true, max_aberto: false }
}

fn fixo(valor: f64) -> Distribuicao {
    Distribuicao::Fixo { valor }
}

fn uniforme(min: f64, max: f64) -> Distribuicao {
    Distribuicao::Uniforme { min, max }
}

fn normal(media: f64, desvio: f64) -> Distribuicao {
    Distribuicao::Normal { media, desvio, min: None, max: None }
}

fn truncada(media: f64, desvio: f64, min: Option<f64>, max: Option<f64>) -> Distribuicao {
    Distribuicao::Normal { media, desvio, min, max }
}

fn triangular(min: f64, moda: f64, max: f64) -> Distribuicao {
    Distribuicao::Triangular { min, moda, max }
}

/// Entrada adimensional sem limite de domínio.
fn livre(d: Distribuicao) -> Entrada {
    (Unidade::Adim, Fonte::Parametrica(d), LIVRE)
}

fn em(d: Distribuicao, dominio: Dominio) -> Entrada {
    (Unidade::Adim, Fonte::Parametrica(d), dominio)
}

fn encadeada(origem: Problema, saida: usize) -> Entrada {
    (Unidade::Adim, Fonte::Encadeada { origem: Box::new(origem), saida }, LIVRE)
}

fn pedido<'a>(problema: &'a Problema, n: u32, condicoes: &'a [CondicaoSi], principal: usize) -> Pedido<'a> {
    Pedido { problema, n, condicoes, principal }
}

fn maior(saida: usize, valor: f64) -> CondicaoSi {
    CondicaoSi { saida, operador: Operador::Maior, valor }
}

/// O código do erro (`validation error: <código>[: detalhe]`).
fn codigo_de<T: std::fmt::Debug>(r: Result<T, SicroError>) -> String {
    let texto = r.unwrap_err().to_string();
    texto.trim_start_matches("validation error: ").split(':').next().unwrap().to_string()
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// Os uniformes das iterações 0..n do subfluxo, tirados direto do gerador.
fn uniformes(semente: u64, chave: &str, n: usize) -> Vec<f64> {
    let mut u = vec![0.0; n];
    Subfluxo::novo(semente, chave, 0).preencher(0, &mut u);
    u
}

/// Média e desvio (divisor M − 1) refeitos por fora, sem ordenar.
fn media_e_desvio(v: &[f64]) -> (f64, f64) {
    let m = v.iter().sum::<f64>() / v.len() as f64;
    let q = v.iter().map(|x| (x - m).powi(2)).sum::<f64>();
    (m, (q / (v.len() - 1) as f64).sqrt())
}

fn perto(obtido: f64, esperado: f64, relativo: f64) -> bool {
    (obtido - esperado).abs() <= relativo * esperado.abs()
}

// ---------------------------------------------------------------- aceite 2: subfluxos

/// Trocar a distribuição de uma entrada, fixá-la ou tirá-la do modelo não muda um bit das amostras das outras.
#[test]
fn subfluxo_de_uma_entrada_nao_depende_das_outras() {
    let (a, b, c) = (uniforme(0.0, 1.0), normal(0.0, 1.0), triangular(-1.0, 0.5, 2.0));
    let base = simular(&problema(&TRES, 77, vec![livre(a.clone()), livre(b), livre(c.clone())]), 5000).unwrap();
    assert_eq!((base.validas, base.falhas.len(), base.saidas.len()), (5000, 0, 3));
    // a entrada uniforme em (0, 1) é o próprio fluxo: a posição é a iteração e a chave é a da entrada
    assert_eq!(bits(&base.saidas[0]), bits(&uniformes(77, "a", 5000)));
    assert_ne!(bits(&base.saidas[0]), bits(&uniformes(77, "b", 5000)));

    let outra = simular(&problema(&TRES, 77, vec![livre(a.clone()), livre(uniforme(5.0, 6.0)), livre(c.clone())]), 5000).unwrap();
    assert_eq!(bits(&outra.saidas[0]), bits(&base.saidas[0]));
    assert_eq!(bits(&outra.saidas[2]), bits(&base.saidas[2]));
    assert_ne!(bits(&outra.saidas[1]), bits(&base.saidas[1]));
    // a nova distribuição de `b` usa os mesmos uniformes: 5 + u
    let ub = uniformes(77, "b", 5000);
    assert!(outra.saidas[1].iter().zip(&ub).all(|(x, u)| x.to_bits() == (5.0 + (6.0 - 5.0) * u).to_bits()));

    let fixa = simular(&problema(&TRES, 77, vec![livre(a.clone()), livre(fixo(3.0)), livre(c.clone())]), 5000).unwrap();
    assert_eq!((bits(&fixa.saidas[0]), bits(&fixa.saidas[2])), (bits(&base.saidas[0]), bits(&base.saidas[2])));
    assert!(fixa.saidas[1].iter().all(|x| *x == 3.0));

    let sem_b = simular(&problema(&DOIS, 77, vec![livre(a.clone()), livre(c.clone())]), 5000).unwrap();
    assert_eq!((bits(&sem_b.saidas[0]), bits(&sem_b.saidas[1])), (bits(&base.saidas[0]), bits(&base.saidas[2])));

    // outra semente: outro fluxo em todas
    let semente = simular(&problema(&DOIS, 78, vec![livre(a), livre(c)]), 5000).unwrap();
    assert!(semente.saidas[0].iter().zip(&base.saidas[0]).all(|(x, y)| x != y));
}

/// O mesmo problema com outra saída pedida (principal ou condição) dá as mesmas amostras: os resumos são iguais.
#[test]
fn outra_saida_pedida_nao_muda_as_amostras() {
    let p = || problema(&PRODUTO, 9, vec![livre(normal(3.0, 0.1)), livre(uniforme(4.0, 6.0))]);
    let (p1, p2) = (p(), p());
    let condicoes = [maior(1, 8.0)];
    let b0 = resolver(&pedido(&p1, 2000, &[], 0)).unwrap();
    let b1 = resolver(&pedido(&p2, 2000, &condicoes, 1)).unwrap();
    assert_eq!(b0.saidas, b1.saidas);
    assert_eq!((b0.validas, &b0.centrais, &b0.faixas), (b1.validas, &b1.centrais, &b1.faixas));
    // o balanço é o da saída pedida: produto (z₁ = 0,1 × 5) e soma (z₁ = 0,1)
    assert!(perto(b0.gum.linhas[0].z.unwrap(), 0.5, 1e-12) && perto(b1.gum.linhas[0].z.unwrap(), 0.1, 1e-12));
    assert_eq!((b0.probabilidades.len(), b0.viradas.len(), b1.probabilidades.len(), b1.viradas.len()), (0, 0, 1, 2));
}

/// D-M: o resultado não depende do tamanho do bloco de trabalho (com falhas e com entrada encadeada no meio).
#[test]
fn resultado_nao_depende_do_bloco() {
    let p = problema_com_falhas(31, 1.03);
    let origem = || problema(&FRENAGEM, 5, vec![livre(triangular(20.0, 30.0, 45.0)), livre(uniforme(0.6, 0.9))]);
    let q = problema(&PASSA, 6, vec![encadeada(origem(), 0), livre(normal(0.0, 1.0))]);
    for bloco in [1usize, 7, 64, 1000, 3000, 100_000] {
        assert_eq!(simular_em_blocos(&p, 3000, bloco).unwrap(), simular_em_blocos(&p, 3000, montecarlo::BLOCO).unwrap(), "bloco {bloco}");
        assert_eq!(simular_em_blocos(&q, 3000, bloco).unwrap(), simular(&q, 3000).unwrap(), "bloco {bloco}");
    }
}

// ---------------------------------------------------------------- aceites 5 e 6: resultado fechado e JCGM 101

/// Quatro entradas iguais no modelo aditivo do JCGM 101, 9.2 (eq. 21: Y = X₁ + X₂ + X₃ + X₄).
fn aditivo(semente: u64, d: [Distribuicao; 4]) -> Problema {
    problema(&SOMA4, semente, d.into_iter().map(livre).collect())
}

/// Aceite 5: soma de quatro normais padrão, M = 10⁶. O erro do Monte Carlo é 2/√M = 0,002 na média e
/// 2/√(2M) = 0,0014 no desvio: as tolerâncias do contrato (0,01) são 5 e 7 desses erros.
#[test]
fn monte_carlo_contra_resultado_fechado() {
    let p = aditivo(5, [normal(0.0, 1.0), normal(0.0, 1.0), normal(0.0, 1.0), normal(0.0, 1.0)]);
    let a = simular(&p, N_MAX).unwrap();
    assert_eq!((a.n, a.validas, a.falhas.len(), a.saidas[0].len()), (1_000_000, 1_000_000, 0, 1_000_000));
    // refeito por fora, sem o `estatistica` do motor
    let (media, desvio) = media_e_desvio(&a.saidas[0]);
    println!("soma de quatro normais, M = 10⁶: média {media:.5}, desvio {desvio:.5}");
    assert!(media.abs() < 0.01, "média {media}");
    assert!((desvio - 2.0).abs() < 0.01, "desvio {desvio}");
    // cada entrada é uma normal padrão: a primeira amostra é Φ⁻¹ dos primeiros uniformes de cada subfluxo
    let primeira: f64 = ["x1", "x2", "x3", "x4"].iter().map(|c| distribuicao::phi_inv(uniformes(5, c, 1)[0])).sum();
    assert!((a.saidas[0][0] - primeira).abs() < 1e-14);
}

/// Aceite 6, JCGM 101:2008, 9.2.2 (tabela 2): quatro normais padrão, M = 10⁶ → y = 0,00, u(y) = 2,00,
/// intervalo de 95 % [−3,92; 3,92]; GUM igual. Tolerâncias: 0,01 em y e u (5 e 7 erros do Monte Carlo);
/// 0,02 em cada ponta (erro do quantil: √(p(1 − p)/M)/f(q) = 0,005).
#[test]
fn jcgm_101_tabela_2_quatro_normais() {
    let p = aditivo(20_261_125, [normal(0.0, 1.0), normal(0.0, 1.0), normal(0.0, 1.0), normal(0.0, 1.0)]);
    let b = resolver(&pedido(&p, N_MAX, &[], 0)).unwrap();
    let r = &b.saidas[0].resumo;
    println!("JCGM 101, tabela 2: y = {:.5}, u = {:.5}, [{:.4}; {:.4}]", r.media, r.desvio, r.percentis[0], r.percentis[6]);
    assert!(r.media.abs() < 0.01 && (r.desvio - 2.0).abs() < 0.01, "y = {}, u = {}", r.media, r.desvio);
    assert!((r.percentis[0] + 3.92).abs() < 0.02 && (r.percentis[6] - 3.92).abs() < 0.02, "[{}; {}]", r.percentis[0], r.percentis[6]);
    assert!(r.percentis[3].abs() < 0.01, "mediana {}", r.percentis[3]);
    // GUM: y = 0, u = 2 exatos; intervalo ±1,96·2 = ±3,92
    assert_eq!((b.gum.central, b.saidas[0].central), (0.0, 0.0));
    assert!((b.gum.incerteza_combinada - 2.0).abs() < 1e-12);
    let (lo, hi) = gum::intervalo(&b.gum);
    assert!((lo + 3.92).abs() < 0.005 && (hi - 3.92).abs() < 0.005, "[{lo}; {hi}]");
    assert_eq!(b.saidas[0].histograma.2.iter().sum::<u32>(), 1_000_000);
}

/// Aceite 6, JCGM 101:2008, 9.2.3 (tabela 3): quatro retangulares de desvio 1 (±√3) → u(y) = 2,00; intervalo
/// de 95 % ±3,88 (analítico, anexo E: 2√3·(2 − (3/5)^¼) = 3,8794); o do GUM continua ±3,92.
#[test]
fn jcgm_101_tabela_3_quatro_retangulares() {
    let a = 3f64.sqrt();
    let p = aditivo(20_261_125, [uniforme(-a, a), uniforme(-a, a), uniforme(-a, a), uniforme(-a, a)]);
    let b = resolver(&pedido(&p, N_MAX, &[], 0)).unwrap();
    let r = &b.saidas[0].resumo;
    println!("JCGM 101, tabela 3: y = {:.5}, u = {:.5}, [{:.4}; {:.4}]", r.media, r.desvio, r.percentis[0], r.percentis[6]);
    assert!(r.media.abs() < 0.01 && (r.desvio - 2.0).abs() < 0.01, "y = {}, u = {}", r.media, r.desvio);
    let analitico = 2.0 * a * (2.0 - 0.6f64.powf(0.25));
    assert!((analitico - 3.8794).abs() < 5e-5);
    assert!((r.percentis[0] + analitico).abs() < 0.02 && (r.percentis[6] - analitico).abs() < 0.02, "[{}; {}]", r.percentis[0], r.percentis[6]);
    // o intervalo do Monte Carlo é mais estreito que o do GUM em 0,04: a diferença que a tabela mostra
    assert!((b.gum.incerteza_combinada - 2.0).abs() < 1e-12);
    let (lo, hi) = gum::intervalo(&b.gum);
    assert!((lo + 3.92).abs() < 0.005 && (hi - 3.92).abs() < 0.005, "[{lo}; {hi}]");
    assert!(hi - r.percentis[6] > 0.02);
    // o suporte da soma é ±4√3
    assert!(r.minimo >= -4.0 * a && r.maximo <= 4.0 * a);
}

/// Aceite 6, JCGM 101:2008, 9.2.4 (tabela 4): a quarta retangular com desvio 10 → u(y) = √103 = 10,149 (a
/// tabela traz 10,1 e 10,2; com uma casa o teste passaria por acaso); Monte Carlo [−17,0; 17,0]; GUM
/// [−19,9; 19,9]. A ponta exata do intervalo de 95 %, pela convolução das quatro retangulares (conta por fora,
/// no relato), é 17,0158: o teste cobra 0,03 dela (5 erros do quantil), além do 0,1 do contrato sobre a tabela.
#[test]
fn jcgm_101_tabela_4_larguras_diferentes() {
    let a = 3f64.sqrt();
    let p = aditivo(20_261_125, [uniforme(-a, a), uniforme(-a, a), uniforme(-a, a), uniforme(-10.0 * a, 10.0 * a)]);
    let b = resolver(&pedido(&p, N_MAX, &[], 0)).unwrap();
    let r = &b.saidas[0].resumo;
    let u = 103f64.sqrt();
    println!("JCGM 101, tabela 4: y = {:.5}, u = {:.5}, [{:.4}; {:.4}]", r.media, r.desvio, r.percentis[0], r.percentis[6]);
    assert!(r.media.abs() < 0.05, "y = {}", r.media);
    assert!((r.desvio - u).abs() < 0.03, "u = {}", r.desvio);
    assert!((r.percentis[0] + 17.0).abs() < 0.1 && (r.percentis[6] - 17.0).abs() < 0.1, "[{}; {}]", r.percentis[0], r.percentis[6]);
    assert!((r.percentis[0] + PONTA_EXATA_9_2_4).abs() < 0.03 && (r.percentis[6] - PONTA_EXATA_9_2_4).abs() < 0.03);
    assert!((b.gum.incerteza_combinada - u).abs() < 1e-12 * u);
    let (lo, hi) = gum::intervalo(&b.gum);
    assert!((lo + 19.9).abs() < 0.05 && (hi - 19.9).abs() < 0.05, "[{lo}; {hi}]");
    // balanço: a quarta entrada pesa 100/103
    let z: Vec<f64> = b.gum.linhas.iter().map(|l| l.z.unwrap()).collect();
    assert!(perto(z[3] * z[3] / (u * u), 100.0 / 103.0, 1e-12) && perto(z[0], 1.0, 1e-12));
}

/// Ponta do intervalo de 95 % do exemplo 9.2.4, pela convolução exata (ver o relato do pacote).
const PONTA_EXATA_9_2_4: f64 = 17.0158;

// ---------------------------------------------------------------- aceites 4 e 7: GUM

/// Aceite 7: modelo linear → u_c = √(Σ cᵢ²uᵢ²), a 10⁻¹²; as frações somam 1.
#[test]
fn gum_do_modelo_linear() {
    let p = problema(&LINEAR, 1, vec![livre(normal(10.0, 0.3)), livre(uniforme(1.0, 4.0)), livre(triangular(0.0, 1.0, 5.0))]);
    let g = gum::propagar(&p, 0).unwrap();
    let u: [f64; 3] = [0.3, 3.0 / 12f64.sqrt(), ((0.0 + 25.0 + 1.0 - 0.0 - 0.0 - 5.0) / 18f64).sqrt()];
    let c: [f64; 3] = [2.0, -3.0, 0.5];
    assert!(perto(g.central, 2.0 * 10.0 - 3.0 * 2.5 + 0.5 * 2.0, 1e-14));
    for i in 0..3 {
        assert!(perto(g.linhas[i].incerteza, u[i], 1e-14), "u{i}");
        // com sinal: Zᵢ = cᵢ·uᵢ
        assert!(perto(g.linhas[i].z.unwrap(), c[i] * u[i], 1e-12), "z{i} = {:?}", g.linhas[i].z);
    }
    let esperado = (0..3).map(|i| (c[i] * u[i]).powi(2)).sum::<f64>().sqrt();
    assert!(perto(g.incerteza_combinada, esperado, 1e-12), "{} × {esperado}", g.incerteza_combinada);
    let fracoes: f64 = g.linhas.iter().map(|l| l.z.unwrap().powi(2) / g.incerteza_combinada.powi(2)).sum();
    assert!((fracoes - 1.0).abs() < 1e-12);
}

/// Aceite 7: produto y = x₁·x₂ → fórmula de primeira ordem u_c² = (x₂·u₁)² + (x₁·u₂)².
#[test]
fn gum_do_produto() {
    let p = problema(&PRODUTO, 1, vec![livre(normal(3.0, 0.1)), livre(normal(5.0, 0.2))]);
    let g = gum::propagar(&p, 0).unwrap();
    assert!(perto(g.central, 15.0, 1e-15));
    assert!(perto(g.linhas[0].z.unwrap(), 0.1 * 5.0, 1e-12) && perto(g.linhas[1].z.unwrap(), 3.0 * 0.2, 1e-12));
    assert!(perto(g.incerteza_combinada, 0.61f64.sqrt(), 1e-12));
    // a outra saída (a soma): u_c = √(0,1² + 0,2²)
    let s = gum::propagar(&p, 1).unwrap();
    assert!(perto(s.central, 8.0, 1e-15) && perto(s.incerteza_combinada, 0.05f64.sqrt(), 1e-12));
    assert_eq!(codigo_de(gum::propagar(&p, 2)), codigo::CONFIG_INVALIDA);
}

/// Aceite 7: lado único quando x̄ − u (ou x̄ + u) sai do domínio; nenhum lado → sem linha; entrada fixa → sem linha.
#[test]
fn gum_de_lado_unico() {
    // y = x²; x̄ = 0,1, u = 0,2, domínio [0, 10]: só o lado de cima → Z = f(0,3) − f(0,1) = 0,08
    let g = gum::propagar(&problema(&QUADRADO, 1, vec![em(normal(0.1, 0.2), dominio(0.0, 10.0))]), 0).unwrap();
    assert!(perto(g.linhas[0].z.unwrap(), 0.08, 1e-12) && perto(g.incerteza_combinada, 0.08, 1e-12));
    // com os dois lados seria (0,09 − 0,01)/2 = 0,04
    let g = gum::propagar(&problema(&QUADRADO, 1, vec![em(normal(0.1, 0.2), dominio(-1.0, 10.0))]), 0).unwrap();
    assert!(perto(g.linhas[0].z.unwrap(), 0.04, 1e-12));
    // só o lado de baixo: x̄ = 9,9 → Z = f(9,9) − f(9,7) = 3,92
    let g = gum::propagar(&problema(&QUADRADO, 1, vec![em(normal(9.9, 0.2), dominio(0.0, 10.0))]), 0).unwrap();
    assert!(perto(g.linhas[0].z.unwrap(), 9.9 * 9.9 - 9.7 * 9.7, 1e-12));
    // ponta aberta: x̄ − u = 0 exato fica fora de (0, 10]
    let g = gum::propagar(&problema(&QUADRADO, 1, vec![em(normal(0.25, 0.25), aberto_embaixo(0.0, 10.0))]), 0).unwrap();
    assert!(perto(g.linhas[0].z.unwrap(), 0.25 - 0.0625, 1e-12));
    // nenhum lado
    let g = gum::propagar(&problema(&QUADRADO, 1, vec![em(normal(0.1, 0.2), dominio(0.05, 0.15))]), 0).unwrap();
    assert_eq!((g.linhas[0].z, g.linhas[0].incerteza, g.incerteza_combinada), (None, 0.2, 0.0));
    // entrada fixa
    let g = gum::propagar(&problema(&PRODUTO, 1, vec![livre(fixo(3.0)), livre(normal(5.0, 0.2))]), 0).unwrap();
    assert_eq!((g.linhas[0].z, g.linhas[0].incerteza), (None, 0.0));
    assert!(perto(g.incerteza_combinada, 0.6, 1e-12));
    // o modelo falha de um lado (polo em 0,5 ± 0,1): x̄ = 0,7, u = 0,15 → só o lado de cima
    let g = gum::propagar(&problema(&POLO, 1, vec![livre(normal(0.7, 0.15))]), 0).unwrap();
    assert!(perto(g.linhas[0].z.unwrap(), 1.0 / 0.35 - 1.0 / 0.2, 1e-12));
}

/// D-P: a incerteza fica na unidade da entrada, a conta é em SI; o centro fora do domínio é erro.
#[test]
fn gum_com_unidade_e_centro_fora_do_dominio() {
    // 72 ± 3,6 km/h = 20 ± 1 m/s; y = x
    let p = problema(&UM, 1, vec![(Unidade::KmH, Fonte::Parametrica(normal(72.0, 3.6)), dominio(0.0, 100.0))]);
    let g = gum::propagar(&p, 0).unwrap();
    assert!(perto(g.central, 20.0, 1e-15) && perto(g.linhas[0].z.unwrap(), 1.0, 1e-12));
    assert_eq!(g.linhas[0].incerteza, 3.6);
    // rampa: −2 % ± 1 % → θ = atan(−0,02); Z = [atan(−0,01) − atan(−0,03)]/2
    let p = problema(&UM, 1, vec![(Unidade::RampaPct, Fonte::Parametrica(normal(-2.0, 1.0)), dominio(-0.5, 0.5))]);
    let g = gum::propagar(&p, 0).unwrap();
    assert!(perto(g.central, (-0.02f64).atan(), 1e-15));
    assert!(perto(g.linhas[0].z.unwrap(), ((-0.01f64).atan() - (-0.03f64).atan()) / 2.0, 1e-12));

    let fora = problema(&UM, 1, vec![em(uniforme(0.0, 4.0), dominio(3.0, 10.0))]);
    let erro = gum::propagar(&fora, 0).unwrap_err().to_string();
    assert_eq!(erro, "validation error: centro_fora_do_dominio: entrada x 0");
    assert_eq!(codigo_de(resolver(&pedido(&fora, 1000, &[], 0))), codigo::CENTRO_FORA_DO_DOMINIO);
    // o modelo falha no centro: o polo
    let erro = gum::propagar(&problema(&POLO, 1, vec![livre(normal(0.5, 0.1))]), 0).unwrap_err().to_string();
    assert_eq!(erro, "validation error: centro_fora_do_dominio: modelo arrasto_nao_positivo");
    // saída que o modelo não escreve: não é número
    let erro = gum::propagar(&problema(&ESQUECE, 1, vec![livre(fixo(1.0))]), 0).unwrap_err().to_string();
    assert_eq!(erro, "validation error: centro_fora_do_dominio: modelo nao_finito");
}

/// Aceite 4: o intervalo do GUM e a faixa da entrada normal usam os bits de `medida::Z_975`; trocado por
/// `phi_inv(0.975)` (2 ulp abaixo), as pontas mudam e o teste acusa.
#[test]
fn intervalo_do_gum_com_os_bits_de_z_975() {
    assert_eq!(Z_975.to_bits(), 0x3fff_5c03_31ee_ff84);
    let as241 = distribuicao::phi_inv(0.975);
    assert_eq!(as241.to_bits(), Z_975.to_bits() - 2);
    let g = GumBruto { central: 0.0, incerteza_combinada: 1.0, linhas: vec![] };
    let (lo, hi) = gum::intervalo(&g);
    assert_eq!((lo.to_bits(), hi.to_bits()), ((-Z_975).to_bits(), Z_975.to_bits()));
    assert_ne!(hi.to_bits(), as241.to_bits());
    let g = GumBruto { central: 1.0, incerteza_combinada: 0.25, linhas: vec![] };
    let (lo, hi) = gum::intervalo(&g);
    assert_eq!((lo.to_bits(), hi.to_bits()), ((1.0 - Z_975 * 0.25).to_bits(), (1.0 + Z_975 * 0.25).to_bits()));
    assert_ne!((lo.to_bits(), hi.to_bits()), ((1.0 - as241 * 0.25).to_bits(), (1.0 + as241 * 0.25).to_bits()));
    // pelo motor: a faixa da entrada normal e o intervalo do GUM de y = x com x ~ N(0, 1)
    let p = problema(&UM, 3, vec![livre(normal(0.0, 1.0))]);
    let b = resolver(&pedido(&p, 1000, &[], 0)).unwrap();
    assert_eq!((b.faixas[0].0.to_bits(), b.faixas[0].1.to_bits()), ((-Z_975).to_bits(), Z_975.to_bits()));
    assert_eq!(gum::intervalo(&b.gum).1.to_bits(), Z_975.to_bits());
}

// ---------------------------------------------------------------- aceite 9: ponto de virada

fn frenagem(d: Distribuicao, mu: Distribuicao) -> Problema {
    problema(&FRENAGEM, 1, vec![em(d, aberto_embaixo(0.0, 1000.0)), em(mu, aberto_embaixo(0.0, 2.0))])
}

/// Aceite 9: raiz conhecida a 10⁻⁹ relativo, `na_faixa` × `fora_da_faixa`, e a raiz em d = 2 m, entre a ponta
/// aberta do domínio (0, 1000] e o primeiro ponto da grade (3,9 m).
#[test]
fn virada_com_raiz_conhecida() {
    let p = frenagem(uniforme(20.0, 40.0), uniforme(0.6, 0.9));
    // limite = v(d = 25, μ = 0,75): vira em d = 25 (μ no centro) e em μ = 25·0,75/30 = 0,625 (d no centro)
    let condicoes = [maior(0, (2.0 * 9.81 * 25.0 * 0.75f64).sqrt())];
    let vd = virada::procurar(&p, &condicoes, 0, 0);
    assert_eq!((vd.condicao, vd.entrada, vd.estado), (0, 0, EstadoVirada::NaFaixa));
    assert!(perto(vd.valor.unwrap(), 25.0, 1e-9), "{:?}", vd.valor);
    let vmu = virada::procurar(&p, &condicoes, 0, 1);
    assert_eq!((vmu.entrada, vmu.estado), (1, EstadoVirada::NaFaixa));
    assert!(perto(vmu.valor.unwrap(), 0.625, 1e-9), "{:?}", vmu.valor);

    // limite = v(d = 2, μ = 0,75): a raiz em d fica antes do primeiro ponto do miolo da grade (1000/256 = 3,9 m)
    let condicoes = [maior(0, (2.0 * 9.81 * 2.0 * 0.75f64).sqrt())];
    let vd = virada::procurar(&p, &condicoes, 0, 0);
    assert_eq!(vd.estado, EstadoVirada::ForaDaFaixa);
    assert!(perto(vd.valor.unwrap(), 2.0, 1e-9), "{:?}", vd.valor);
    // e em μ = 2·0,75/30 = 0,05, fora da faixa 0,6–0,9
    let vmu = virada::procurar(&p, &condicoes, 0, 1);
    assert_eq!(vmu.estado, EstadoVirada::ForaDaFaixa);
    assert!(perto(vmu.valor.unwrap(), 0.05, 1e-9), "{:?}", vmu.valor);

    // a faixa é fechada: a virada na ponta da faixa conta como dentro
    let p = problema(&UM, 1, vec![em(uniforme(2.0, 3.0), dominio(0.0, 256.0))]);
    assert_eq!(virada::procurar(&p, &[maior(0, 3.0)], 0, 0).estado, EstadoVirada::NaFaixa);
    assert_eq!(virada::procurar(&p, &[maior(0, 3.5)], 0, 0).estado, EstadoVirada::ForaDaFaixa);
    // o operador não muda a raiz
    for operador in [Operador::Maior, Operador::MaiorIgual, Operador::Menor, Operador::MenorIgual] {
        assert_eq!(virada::procurar(&p, &[CondicaoSi { saida: 0, operador, valor: 2.75 }], 0, 0).valor, Some(2.75));
    }
}

/// Aceite 9: `g(m) = 0` exato na bisseção para e devolve `m`; a raiz exata num ponto da grade nem bisseciona.
/// Conta as avaliações do modelo: 1 do centro + 257 da grade + as da bisseção.
#[test]
fn virada_com_zero_exato() {
    let p = problema(&CONTADO, 1, vec![em(fixo(100.0), dominio(0.0, 256.0))]);
    let chamadas = || CONTADO.chamadas.load(Ordering::Relaxed);
    // grade nos inteiros; g(0) = −0,5 e g(1) = 0,5: a primeira bisseção cai em 0,5, onde g = 0
    let antes = chamadas();
    let v = virada::procurar(&p, &[maior(0, 0.5)], 0, 0);
    assert_eq!((v.valor, v.estado), (Some(0.5), EstadoVirada::ForaDaFaixa));
    assert_eq!(chamadas() - antes, 1 + 257 + 1);
    // raiz num ponto da grade
    let antes = chamadas();
    let v = virada::procurar(&p, &[maior(0, 3.0)], 0, 0);
    assert_eq!(v.valor, Some(3.0));
    assert_eq!(chamadas() - antes, 1 + 257);
    // raiz no centro, que é a faixa da entrada fixa: dentro
    assert_eq!(virada::procurar(&p, &[maior(0, 100.0)], 0, 0).estado, EstadoVirada::NaFaixa);
    // sem zero exato: os 60 passos (o f64 de 0,001 tem 62 casas binárias; a bisseção de [0, 1] não chega nele)
    let antes = chamadas();
    let v = virada::procurar(&p, &[maior(0, 0.001)], 0, 0);
    assert!(perto(v.valor.unwrap(), 0.001, 1e-14));
    assert_eq!(chamadas() - antes, 1 + 257 + 60);
    // o f64 de 1/3 tem 54 casas binárias: o 54º ponto médio é ele, g = 0 e a bisseção para ali
    let antes = chamadas();
    let v = virada::procurar(&p, &[maior(0, 1.0 / 3.0)], 0, 0);
    assert_eq!(v.valor, Some(1.0 / 3.0));
    assert_eq!(chamadas() - antes, 1 + 257 + 54);
    // raiz nas pontas fechadas do domínio
    assert_eq!(virada::procurar(&p, &[maior(0, 0.0)], 0, 0).valor, Some(0.0));
    assert_eq!(virada::procurar(&p, &[maior(0, 256.0)], 0, 0).valor, Some(256.0));
}

/// Aceite 9: `nao_vira` quando a condição não muda de lado no domínio, quando o modelo falha na bisseção e
/// quando o pedido não faz sentido; a ponta aberta fica fora.
#[test]
fn virada_que_nao_vira() {
    let nao_vira = |p: &Problema, valor: f64| {
        let v = virada::procurar(p, &[maior(0, valor)], 0, 0);
        v.estado == EstadoVirada::NaoVira && v.valor.is_none()
    };
    let p = problema(&UM, 1, vec![em(uniforme(2.0, 3.0), dominio(0.0, 256.0))]);
    assert!(nao_vira(&p, 1000.0) && nao_vira(&p, -1.0));
    // domínio aberto nas duas pontas: a raiz na ponta não existe
    let aberto = Dominio { min: 0.0, max: 256.0, min_aberto: true, max_aberto: true };
    let p = problema(&UM, 1, vec![em(uniforme(2.0, 3.0), aberto)]);
    assert!(nao_vira(&p, 0.0) && nao_vira(&p, 256.0));
    assert!(perto(virada::procurar(&p, &[maior(0, 1e-3)], 0, 0).valor.unwrap(), 1e-3, 1e-9));
    assert!(perto(virada::procurar(&p, &[maior(0, 255.9999)], 0, 0).valor.unwrap(), 255.9999, 1e-9));
    // troca de sinal em volta de um polo: o modelo falha no meio do intervalo
    let p = problema(&POLO, 1, vec![em(fixo(5.0), dominio(0.0, 256.0))]);
    assert!(nao_vira(&p, 0.0));
    // mas 1/(x − 0,5) = 0,25 tem raiz em 4,5
    assert!(perto(virada::procurar(&p, &[maior(0, 0.25)], 0, 0).valor.unwrap(), 4.5, 1e-9));
    // pedido sem sentido: condição, entrada ou saída que não existem
    let p = problema(&UM, 1, vec![em(uniforme(2.0, 3.0), dominio(0.0, 256.0))]);
    assert_eq!(virada::procurar(&p, &[maior(0, 2.5)], 1, 0).estado, EstadoVirada::NaoVira);
    assert_eq!(virada::procurar(&p, &[maior(0, 2.5)], 0, 1).estado, EstadoVirada::NaoVira);
    assert_eq!(virada::procurar(&p, &[maior(1, 2.5)], 0, 0).estado, EstadoVirada::NaoVira);
}

/// Aceite 9: função não monótona (raízes em 3 e 7) → a de ponto médio mais perto do centro; no empate, a de x maior.
#[test]
fn virada_nao_monotona_escolhe_a_mais_perto_do_centro() {
    let raiz = |centro: f64| virada::procurar(&problema(&PARABOLA, 1, vec![em(fixo(centro), dominio(0.0, 10.0))]), &[maior(0, 0.0)], 0, 0).valor.unwrap();
    assert!(perto(raiz(6.0), 7.0, 1e-9));
    assert!(perto(raiz(4.0), 3.0, 1e-9));
    assert!(perto(raiz(0.5), 3.0, 1e-9) && perto(raiz(9.5), 7.0, 1e-9));
    // centro em 5: os dois intervalos da grade têm o ponto médio à mesma distância (2,01171875)
    assert!(perto(raiz(5.0), 7.0, 1e-9));
}

/// Aceite 9: a virada sai na saída da condição, não na principal; por condição e, dentro, por entrada; o valor
/// volta na unidade da entrada.
#[test]
fn virada_na_saida_da_condicao() {
    // saídas: p = x₁·x₂ (principal) e s = x₁ + x₂. Condição s > 9 com x₂ = 5: vira em x₁ = 4 (em p seria 1,8)
    let p = problema(&PRODUTO, 4, vec![em(uniforme(2.0, 4.5), dominio(0.0, 10.0)), em(normal(5.0, 0.2), dominio(0.0, 10.0))]);
    let condicoes = [maior(1, 9.0), CondicaoSi { saida: 0, operador: Operador::MenorIgual, valor: 9.0 }];
    let b = resolver(&pedido(&p, 2000, &condicoes, 0)).unwrap();
    let resumo: Vec<(usize, usize, EstadoVirada)> = b.viradas.iter().map(|v| (v.condicao, v.entrada, v.estado)).collect();
    assert_eq!(
        resumo,
        [(0, 0, EstadoVirada::NaFaixa), (0, 1, EstadoVirada::ForaDaFaixa), (1, 0, EstadoVirada::ForaDaFaixa), (1, 1, EstadoVirada::ForaDaFaixa)]
    );
    // centro: x₁ = 3,25; x₂ = 5
    let esperado = [4.0, 9.0 - 3.25, 9.0 / 5.0, 9.0 / 3.25];
    for (v, e) in b.viradas.iter().zip(esperado) {
        assert!(perto(v.valor.unwrap(), e, 1e-9), "{v:?} × {e}");
    }
    // as probabilidades saem na mesma ordem das condições, sobre as válidas
    assert_eq!((b.probabilidades.len(), b.probabilidades[0].validas, b.probabilidades[1].validas), (2, 2000, 2000));
    // unidade: 72 km/h = 20 m/s
    let p = problema(&UM, 1, vec![(Unidade::KmH, Fonte::Parametrica(normal(60.0, 5.0)), dominio(0.0, 100.0))]);
    let v = virada::procurar(&p, &[maior(0, 20.0)], 0, 0);
    assert!(perto(v.valor.unwrap(), 72.0, 1e-9) && v.estado == EstadoVirada::ForaDaFaixa);
    let v = virada::procurar(&p, &[maior(0, 18.0)], 0, 0);
    assert!(perto(v.valor.unwrap(), 64.8, 1e-9) && v.estado == EstadoVirada::NaFaixa);
}

// ---------------------------------------------------------------- aceite 10: falhas

/// x ~ U(0, `max_x`) com domínio [0, 1]; w e z ~ U(0, 1). Falha por domínio (x > 1), por modelo (w < 0,005) e
/// por saída não finita (z < 0,002).
fn problema_com_falhas(semente: u64, max_x: f64) -> Problema {
    problema(&FALHAS3, semente, vec![em(uniforme(0.0, max_x), dominio(0.0, 1.0)), livre(uniforme(0.0, 1.0)), livre(uniforme(0.0, 1.0))])
}

/// Aceite 10: as contagens de falha batem com a recontagem feita por fora a partir dos uniformes do gerador; a
/// primeira falha da iteração (ordem canônica) é a que conta; as probabilidades são só sobre as válidas.
#[test]
fn falhas_contadas_com_o_motivo() {
    const N: usize = 20_000;
    let p = problema_com_falhas(31, 1.03);
    let a = simular(&p, N as u32).unwrap();
    // recontagem independente
    let (ux, uw, uz) = (uniformes(31, "x", N), uniformes(31, "w", N), uniformes(31, "z", N));
    let (mut dominio_, mut modelo, mut nao_finito) = (0u32, 0u32, 0u32);
    let (mut s, mut r) = (Vec::new(), Vec::new());
    for i in 0..N {
        let x = 0.0 + (1.03 - 0.0) * ux[i];
        if x > 1.0 {
            dominio_ += 1;
        } else if uw[i] < 0.005 {
            modelo += 1;
        } else if uz[i] < 0.002 {
            nao_finito += 1;
        } else {
            s.push(x + uw[i]);
            r.push((uz[i] - 0.002).sqrt());
        }
    }
    assert!(dominio_ > 400 && modelo > 50 && nao_finito > 15, "{dominio_} {modelo} {nao_finito}");
    let esperadas = vec![
        (falha::ENTRADA_FORA_DO_DOMINIO.to_string(), dominio_),
        (falha::ARRASTO_NAO_POSITIVO.to_string(), modelo),
        (falha::NAO_FINITO.to_string(), nao_finito),
    ];
    assert_eq!(a.falhas, esperadas);
    assert_eq!((a.n, a.validas), (N as u32, N as u32 - dominio_ - modelo - nao_finito));
    assert_eq!((bits(&a.saidas[0]), bits(&a.saidas[1])), (bits(&s), bits(&r)));

    // probabilidade: favoráveis contadas só nas válidas
    let condicoes = [maior(0, 1.0), CondicaoSi { saida: 1, operador: Operador::MenorIgual, valor: 0.5 }];
    let b = resolver(&pedido(&p, N as u32, &condicoes, 0)).unwrap();
    assert_eq!((b.n, b.validas, &b.falhas), (a.n, a.validas, &esperadas));
    assert_eq!(b.probabilidades[0].favoraveis as usize, s.iter().filter(|v| **v > 1.0).count());
    assert_eq!(b.probabilidades[1].favoraveis as usize, r.iter().filter(|v| **v <= 0.5).count());
    assert!(b.probabilidades.iter().all(|q| q.validas == a.validas && q.favoraveis < q.validas));
    assert_eq!(b.saidas[0].histograma.2.iter().sum::<u32>(), a.validas);
    // o resumo é o das válidas, refeito por fora
    let (media, desvio) = media_e_desvio(&s);
    assert!(perto(b.saidas[0].resumo.media, media, 1e-12) && perto(b.saidas[0].resumo.desvio, desvio, 1e-12));
}

/// Aceite 10: menos de 100 válidas → `amostras_insuficientes`; falhas acima de 5 % → o mesmo erro; 5 % exatos passam.
#[test]
fn falhas_demais_recusam_o_calculo() {
    const N: usize = 1000;
    // o limiar que deixa exatamente `k` uniformes abaixo dele
    let mut u = uniformes(8, "x", N);
    u.sort_by(f64::total_cmp);
    let limiar = |k: usize| (u[k - 1] + u[k]) / 2.0;
    let com = |k: usize| problema(&LIMIAR, 8, vec![livre(uniforme(0.0, 1.0)), livre(fixo(limiar(k)))]);
    // 50 falhas em 1000 = 5 % exatos: passa
    let a = simular(&com(50), N as u32).unwrap();
    assert_eq!((a.validas, &a.falhas), (950, &vec![(falha::ARRASTO_NAO_POSITIVO.to_string(), 50)]));
    assert!(a.saidas[0].iter().all(|x| *x >= limiar(50)));
    // 51: recusa
    let erro = simular(&com(51), N as u32).unwrap_err().to_string();
    assert_eq!(erro, "validation error: amostras_insuficientes: 51 falhas em 1000");
    assert_eq!(codigo_de(resolver(&pedido(&com(51), N as u32, &[], 0))), codigo::AMOSTRAS_INSUFICIENTES);
    // 99 válidas (901 falhas)
    let erro = simular(&com(901), N as u32).unwrap_err().to_string();
    assert_eq!(erro, "validation error: amostras_insuficientes: 99 válidas");
    // 100 válidas já não são "menos de 100": o que recusa são as 900 falhas
    assert_eq!(simular(&com(900), N as u32).unwrap_err().to_string(), "validation error: amostras_insuficientes: 900 falhas em 1000");
    // entrada fixa fora do domínio: todas as iterações falham no domínio
    let p = problema(&UM, 8, vec![em(fixo(11.0), dominio(0.0, 10.0))]);
    assert_eq!(codigo_de(simular(&p, N as u32)), codigo::AMOSTRAS_INSUFICIENTES);
}

/// Aceite 10: o teto de memória (5 saídas × 10⁶ = 5·10⁶ > 4·10⁶) devolve `memoria` sem rodar o laço nem
/// avaliar o modelo; N fora da faixa é `config_invalida`.
#[test]
fn teto_de_memoria_e_faixa_de_iteracoes() {
    let p = problema(&CINCO, 1, vec![livre(uniforme(0.0, 1.0))]);
    let antes = CINCO.chamadas.load(Ordering::Relaxed);
    assert_eq!(codigo_de(simular(&p, N_MAX)), codigo::MEMORIA);
    assert_eq!(codigo_de(resolver(&pedido(&p, N_MAX, &[], 0))), codigo::MEMORIA);
    assert_eq!(codigo_de(simular(&p, 800_001)), codigo::MEMORIA);
    assert_eq!(CINCO.chamadas.load(Ordering::Relaxed), antes, "o modelo não pode ser avaliado");
    // no teto exato passa (4·10⁶ não é maior que 4·10⁶)
    assert!(montecarlo::conferir_teto(800_000, 5).is_ok() && montecarlo::conferir_teto(N_MAX, 4).is_ok());
    assert_eq!(montecarlo::VALORES_MAX, 4_000_000);
    // e o modelo de 5 saídas roda com N pequeno: y_k = x + k
    let a = simular(&p, N_MIN).unwrap();
    assert!(a.saidas.len() == 5 && a.saidas[4].iter().zip(&a.saidas[0]).all(|(y4, y0)| *y4 == y0 + 4.0));

    let um = problema(&UM, 1, vec![livre(uniforme(0.0, 1.0))]);
    for n in [0, 999, N_MAX + 1, u32::MAX] {
        assert_eq!(codigo_de(simular(&um, n)), codigo::CONFIG_INVALIDA, "{n}");
        assert_eq!(codigo_de(resolver(&pedido(&um, n, &[], 0))), codigo::CONFIG_INVALIDA, "{n}");
    }
    // saída principal e condição que o modelo não tem; limite que não é número
    assert_eq!(codigo_de(resolver(&pedido(&um, 1000, &[], 1))), codigo::CONFIG_INVALIDA);
    assert_eq!(codigo_de(resolver(&pedido(&um, 1000, &[maior(1, 0.5)], 0))), codigo::CONFIG_INVALIDA);
    assert_eq!(codigo_de(resolver(&pedido(&um, 1000, &[maior(0, f64::NAN)], 0))), codigo::CONFIG_INVALIDA);
}

/// D-M: falha de código fora de `avisos::FALHAS` é contada e vem depois das da lista; a saída que o modelo não
/// escreve é `nao_finito`.
#[test]
fn falha_fora_da_lista_e_contada() {
    let p = problema(&FORA_DA_LISTA, 12, vec![livre(uniforme(0.0, 1.0))]);
    let a = simular(&p, 10_000).unwrap();
    let u = uniformes(12, "x", 10_000);
    let (baixo, alto) = (u.iter().filter(|x| **x < 0.01).count() as u32, u.iter().filter(|x| **x > 0.99).count() as u32);
    assert!(baixo > 50 && alto > 50);
    assert_eq!(a.falhas, vec![(falha::ARRASTO_NAO_POSITIVO.to_string(), alto), ("quase_colinear".to_string(), baixo)]);
    assert_eq!(a.validas, 10_000 - baixo - alto);
    // o centro do ESQUECE já recusa; no laço, toda iteração é `nao_finito`
    let p = problema(&ESQUECE, 12, vec![livre(uniforme(0.0, 1.0))]);
    assert_eq!(simular(&p, 1000).unwrap_err().to_string(), "validation error: amostras_insuficientes: 0 válidas");
}

// ---------------------------------------------------------------- aceite 11: entrada encadeada

/// Origem: a frenagem simples com d triangular e μ uniforme (saídas v e f).
fn origem(semente: u64) -> Problema {
    problema(&FRENAGEM, semente, vec![em(triangular(20.0, 30.0, 45.0), aberto_embaixo(0.0, 1000.0)), em(uniforme(0.6, 0.9), aberto_embaixo(0.0, 2.0))])
}

/// Aceite 11: as amostras da entrada encadeada são, bit a bit, as da saída da origem rodada sozinha; com outro N,
/// o prefixo; a faixa dela em `Bruto.faixas` são os percentis 2,5 e 97,5 da saída da origem.
#[test]
fn encadeada_usa_as_amostras_da_origem() {
    let destino = |saida: usize| problema(&PASSA, 22, vec![encadeada(origem(11), saida), livre(fixo(0.0))]);
    let sozinha = simular(&origem(11), 3000).unwrap();
    for saida in [0, 1] {
        let a = simular(&destino(saida), 3000).unwrap();
        assert_eq!((a.validas, a.falhas.len()), (3000, 0));
        assert_eq!(bits(&a.saidas[0]), bits(&sozinha.saidas[saida]), "saída {saida}");
    }
    // a semente do destino não entra nos sorteios da origem
    let outro = problema(&PASSA, 23, vec![encadeada(origem(11), 0), livre(fixo(0.0))]);
    assert_eq!(bits(&simular(&outro, 3000).unwrap().saidas[0]), bits(&sozinha.saidas[0]));
    // N diferente = prefixo
    let curto = simular(&destino(0), 1000).unwrap();
    assert_eq!(bits(&curto.saidas[0]), bits(&sozinha.saidas[0][..1000]));

    // faixa da encadeada: P2,5 e P97,5 da saída da origem rodada sozinha com o mesmo N
    let (d, o) = (destino(0), origem(11));
    let b = resolver(&pedido(&d, 3000, &[maior(0, 21.0)], 0)).unwrap();
    let bo = resolver(&pedido(&o, 3000, &[], 0)).unwrap();
    let ro = &bo.saidas[0].resumo;
    assert_eq!((b.faixas[0].0.to_bits(), b.faixas[0].1.to_bits()), (ro.percentis[0].to_bits(), ro.percentis[6].to_bits()));
    assert_eq!(b.faixas[1], (0.0, 0.0));
    // e o resumo da saída que repassa a entrada é o da origem
    assert_eq!(&b.saidas[0].resumo, ro);
    // centro e incerteza da encadeada: o caso central e a incerteza combinada da origem, em SI
    assert_eq!((b.centrais[0].to_bits(), b.centrais_si[0].to_bits()), (bo.gum.central.to_bits(), bo.gum.central.to_bits()));
    assert_eq!(b.gum.linhas[0].incerteza.to_bits(), bo.gum.incerteza_combinada.to_bits());
    // y = a: o Z da encadeada é a própria incerteza (a 1 ulp da conta de ±u)
    assert!(perto(b.gum.linhas[0].z.unwrap(), bo.gum.incerteza_combinada, 1e-12));
    // a virada da encadeada sai em SI e é julgada pela faixa dos percentis
    let v = b.viradas[0];
    assert!(perto(v.valor.unwrap(), 21.0, 1e-9));
    assert_eq!(v.estado, if ro.percentis[0] <= 21.0 && 21.0 <= ro.percentis[6] { EstadoVirada::NaFaixa } else { EstadoVirada::ForaDaFaixa });
    assert_eq!(v.estado, EstadoVirada::NaFaixa);
    let fora = resolver(&pedido(&d, 3000, &[maior(0, ro.percentis[6] + 0.5)], 0)).unwrap().viradas[0];
    assert_eq!(fora.estado, EstadoVirada::ForaDaFaixa);
    // a unidade declarada na entrada encadeada não entra na conta: o valor é a saída da origem, em SI
    let em_km_h = problema(&PASSA, 22, vec![(Unidade::KmH, Fonte::Encadeada { origem: Box::new(origem(11)), saida: 0 }, LIVRE), livre(fixo(0.0))]);
    assert_eq!(resolver(&pedido(&em_km_h, 3000, &[maior(0, 21.0)], 0)).unwrap(), b);
}

/// D-M: a iteração em que a origem falha conta como falha `origem` no destino, e as demais amostras continuam
/// sendo as da origem.
#[test]
fn encadeada_com_falha_na_origem() {
    let origem_que_falha = || problema_com_falhas(31, 1.03);
    let sozinha = simular(&origem_que_falha(), 5000).unwrap();
    let falhas_da_origem: u32 = sozinha.falhas.iter().map(|(_, n)| n).sum();
    assert!(falhas_da_origem > 100);
    let destino = problema(&PASSA, 22, vec![encadeada(origem_que_falha(), 0), livre(fixo(0.0))]);
    let a = simular(&destino, 5000).unwrap();
    assert_eq!(a.falhas, vec![(falha::ORIGEM.to_string(), falhas_da_origem)]);
    assert_eq!(bits(&a.saidas[0]), bits(&sozinha.saidas[0]));
    // a falha de uma entrada anterior (ordem canônica) ganha da falha da origem: b fora do domínio em toda iteração
    let destino = problema(&PASSA, 22, vec![em(fixo(-1.0), dominio(0.0, 1.0)), encadeada(origem_que_falha(), 0)]);
    assert_eq!(codigo_de(simular(&destino, 1000)), codigo::AMOSTRAS_INSUFICIENTES);
    // com as duas falhando em parte (origem 1,7 %; a outra 2 %): na iteração em que as duas falham, conta a da
    // entrada que vem primeiro na ordem canônica
    const M: usize = 20_000;
    let leve = || problema_com_falhas(31, 1.01);
    let sozinha = simular(&leve(), M as u32).unwrap();
    // a origem falha na iteração i quando x > 1, w < 0,005 ou z < 0,002 (os uniformes dela)
    let (ux, uw, uz) = (uniformes(31, "x", M), uniformes(31, "w", M), uniformes(31, "z", M));
    let da_origem: Vec<bool> = (0..M).map(|i| 1.01 * ux[i] > 1.0 || uw[i] < 0.005 || uz[i] < 0.002).collect();
    let todas_da_origem = da_origem.iter().filter(|f| **f).count() as u32;
    assert_eq!(todas_da_origem, sozinha.falhas.iter().map(|(_, n)| n).sum::<u32>());
    for encadeada_primeiro in [false, true] {
        let outra = em(uniforme(0.0, 1.02), dominio(0.0, 1.0));
        let (entradas, chave) = if encadeada_primeiro { (vec![encadeada(leve(), 0), outra], "b") } else { (vec![outra, encadeada(leve(), 0)], "a") };
        let a = simular(&problema(&PASSA, 22, entradas), M as u32).unwrap();
        let fora: Vec<bool> = uniformes(22, chave, M).iter().map(|u| 1.02 * u > 1.0).collect();
        let todas_fora = fora.iter().filter(|f| **f).count() as u32;
        let as_duas = (0..M).filter(|i| fora[*i] && da_origem[*i]).count() as u32;
        assert!(as_duas > 0, "sem iteração com as duas falhas o teste não mede a ordem");
        let (do_dominio, de_origem) = if encadeada_primeiro { (todas_fora - as_duas, todas_da_origem) } else { (todas_fora, todas_da_origem - as_duas) };
        assert_eq!(a.falhas, vec![(falha::ENTRADA_FORA_DO_DOMINIO.to_string(), do_dominio), (falha::ORIGEM.to_string(), de_origem)], "{chave}");
        assert_eq!(a.validas, M as u32 - do_dominio - de_origem);
    }
    // a saída da origem fora do domínio da entrada do destino é falha de domínio, não de origem
    let estreito = (Unidade::Adim, Fonte::Encadeada { origem: Box::new(origem(11)), saida: 1 }, dominio(0.0, 0.89));
    let a = simular(&problema(&PASSA, 22, vec![estreito, livre(fixo(0.0))]), 5000).unwrap();
    let mu = uniformes(11, "mu", 5000);
    let acima = mu.iter().filter(|u| 0.6 + (0.9 - 0.6) * **u > 0.89).count() as u32;
    assert_eq!(a.falhas, vec![(falha::ENTRADA_FORA_DO_DOMINIO.to_string(), acima)]);
}

/// Cadeia de cálculos: `niveis` níveis de origem abaixo do topo, cada um com a sua semente. Cada nível soma
/// uma uniforme em (0, 1) à saída `s` do anterior.
fn cadeia(niveis: u32) -> Problema {
    let mut p = problema(&UM, 100, vec![livre(normal(10.0, 1.0))]);
    for nivel in 1..=niveis {
        let saida = if nivel == 1 { 0 } else { 1 };
        p = problema(&PASSA, 100 + u64::from(nivel), vec![encadeada(p, saida), livre(uniforme(0.0, 1.0))]);
    }
    p
}

/// Árvore em que cada cálculo tem quatro entradas encadeadas, até `niveis` níveis: 4 + 16 + … entradas.
fn arvore(niveis: u32, semente: &mut u64) -> Problema {
    *semente += 1;
    let minha = *semente;
    if niveis == 0 {
        return aditivo(minha, [normal(0.0, 1.0), normal(0.0, 1.0), normal(0.0, 1.0), normal(0.0, 1.0)]);
    }
    let entradas = (0..4).map(|_| encadeada(arvore(niveis - 1, semente), 0)).collect();
    problema(&SOMA4, minha, entradas)
}

/// Árvore de 4 + 16 + 64 entradas encadeadas e 64 folhas, `de_tres` delas com 3 entradas e as outras com 2:
/// 212 + `de_tres` entradas ao todo.
fn arvore_de_folhas(nivel: u32, de_tres: usize, semente: &mut u64, folhas: &mut usize) -> Problema {
    *semente += 1;
    let minha = *semente;
    if nivel == 3 {
        *folhas += 1;
        let n = || livre(normal(0.0, 1.0));
        return if *folhas <= de_tres { problema(&TRES, minha, vec![n(), n(), n()]) } else { problema(&DOIS, minha, vec![n(), n()]) };
    }
    let entradas = (0..4).map(|_| encadeada(arvore_de_folhas(nivel + 1, de_tres, semente, folhas), 0)).collect();
    problema(&SOMA4, minha, entradas)
}

/// Aceite 11: profundidade 5 → `encadeamento` (4 passa); mais de 256 entradas na árvore → `encadeamento`;
/// a mesma semente em dois cálculos da árvore → `semente_repetida`; entradas fora da forma → `entrada_invalida`.
#[test]
fn encadeamento_tem_limite() {
    let quatro = cadeia(4);
    let b = resolver(&pedido(&quatro, 1000, &[], 1)).unwrap();
    assert_eq!((b.validas, b.centrais.len()), (1000, 2));
    // a cadeia soma 0,5 por nível: o centro da saída `s` do topo é 10 + 4·0,5
    assert!(perto(b.saidas[1].central, 12.0, 1e-14));
    let cinco = cadeia(5);
    assert_eq!(resolver(&pedido(&cinco, 1000, &[], 0)).unwrap_err().to_string(), "validation error: encadeamento: profundidade");
    assert_eq!(codigo_de(simular(&cinco, 1000)), codigo::ENCADEAMENTO);
    assert_eq!(codigo_de(gum::propagar(&cinco, 0)), codigo::ENCADEAMENTO);
    assert_eq!(virada::procurar(&cinco, &[maior(0, 10.0)], 0, 0).estado, EstadoVirada::NaoVira);

    // 4 + 16 + 64 = 84 entradas passam; com mais um nível são 340
    let media = arvore(2, &mut 1000);
    assert!(resolver(&pedido(&media, 1000, &[], 0)).is_ok());
    let grande = arvore(3, &mut 2000);
    assert_eq!(resolver(&pedido(&grande, 1000, &[], 0)).unwrap_err().to_string(), "validation error: encadeamento: entradas");
    // na fronteira: 256 entradas passam, 257 não
    assert!(resolver(&pedido(&arvore_de_folhas(0, 44, &mut 3000, &mut 0), 1000, &[], 0)).is_ok());
    assert_eq!(codigo_de(resolver(&pedido(&arvore_de_folhas(0, 45, &mut 3000, &mut 0), 1000, &[], 0))), codigo::ENCADEAMENTO);

    // a mesma semente no topo e num neto; e em duas origens irmãs
    let neto = problema(&PASSA, 7, vec![encadeada(problema(&PASSA, 8, vec![encadeada(origem(7), 0), livre(fixo(0.0))]), 0), livre(fixo(0.0))]);
    assert_eq!(codigo_de(resolver(&pedido(&neto, 1000, &[], 0))), codigo::SEMENTE_REPETIDA);
    assert_eq!(codigo_de(simular(&neto, 1000)), codigo::SEMENTE_REPETIDA);
    let irmas = problema(&PASSA, 7, vec![encadeada(origem(9), 0), encadeada(origem(9), 1)]);
    assert_eq!(codigo_de(resolver(&pedido(&irmas, 1000, &[], 0))), codigo::SEMENTE_REPETIDA);
    let distintas = problema(&PASSA, 7, vec![encadeada(origem(9), 0), encadeada(origem(10), 1)]);
    assert!(resolver(&pedido(&distintas, 1000, &[], 0)).is_ok());

    // entradas que não são as da forma, na ordem; saída da origem que não existe; encadeada sem origem
    let mut trocado = origem(1);
    trocado.entradas.swap(0, 1);
    assert_eq!(codigo_de(resolver(&pedido(&trocado, 1000, &[], 0))), codigo::ENTRADA_INVALIDA);
    let mut faltando = origem(1);
    faltando.entradas.pop();
    assert_eq!(codigo_de(resolver(&pedido(&faltando, 1000, &[], 0))), codigo::ENTRADA_INVALIDA);
    let sem_saida = problema(&PASSA, 7, vec![encadeada(origem(9), 2), livre(fixo(0.0))]);
    assert_eq!(codigo_de(resolver(&pedido(&sem_saida, 1000, &[], 0))), codigo::ENTRADA_INVALIDA);
    let sem_origem = problema(&UM, 7, vec![livre(Distribuicao::Encadeada)]);
    assert_eq!(codigo_de(resolver(&pedido(&sem_origem, 1000, &[], 0))), codigo::ENTRADA_INVALIDA);
    // distribuição inválida: recusada antes de sortear
    let invertida = problema(&UM, 7, vec![livre(uniforme(2.0, 1.0))]);
    assert_eq!(codigo_de(resolver(&pedido(&invertida, 1000, &[], 0))), codigo::ENTRADA_INVALIDA);
    assert_eq!(codigo_de(simular(&invertida, 1000)), codigo::ENTRADA_INVALIDA);
}

// ---------------------------------------------------------------- aceite 12: teste de ouro

/// Configuração de ouro do contrato: N = 20 000, três entradas (uma triangular, uma uniforme, uma normal, esta
/// em km/h) e uma condição (v > 22 m/s).
fn problema_de_ouro(semente: u64) -> Problema {
    problema(
        &OURO,
        semente,
        vec![
            (Unidade::M, Fonte::Parametrica(triangular(28.0, 30.0, 33.0)), aberto_embaixo(0.0, 1000.0)),
            (Unidade::Adim, Fonte::Parametrica(uniforme(0.7, 0.8)), aberto_embaixo(0.0, 2.0)),
            (Unidade::KmH, Fonte::Parametrica(normal(20.0, 3.0)), dominio(0.0, 100.0)),
        ],
    )
}

/// Segunda configuração de ouro (além do contrato), para o Windows conferir o resto do motor: entrada fixa,
/// normal truncada, rampa em % (atan, tan, cos, sen) e `v_f` encadeada na primeira configuração; duas condições.
fn problema_de_ouro_encadeado() -> Problema {
    problema(
        &OURO_EM_RAMPA,
        7,
        vec![
            (Unidade::M, Fonte::Parametrica(fixo(27.5)), aberto_embaixo(0.0, 1000.0)),
            (Unidade::Adim, Fonte::Parametrica(truncada(0.75, 0.05, Some(0.65), Some(0.9))), aberto_embaixo(0.0, 2.0)),
            (Unidade::RampaPct, Fonte::Parametrica(uniforme(-3.0, -1.0)), dominio(-mat::PI / 6.0, mat::PI / 6.0)),
            (Unidade::MS, Fonte::Encadeada { origem: Box::new(problema_de_ouro(20_261_126)), saida: 0 }, dominio(0.0, 100.0)),
        ],
    )
}

enum Numero {
    F(f64),
    U(u64),
    T(String),
}

/// Todos os números do `Bruto`, em ordem fixa, com um nome cada (o nome não entra no hash).
fn numeros(b: &Bruto) -> Vec<(String, Numero)> {
    let mut v: Vec<(String, Numero)> = Vec::new();
    let mut f = |nome: String, x: f64| v.push((nome, Numero::F(x)));
    for (i, x) in b.centrais.iter().enumerate() {
        f(format!("central.{i}"), *x);
        f(format!("central_si.{i}"), b.centrais_si[i]);
        f(format!("faixa.{i}.min"), b.faixas[i].0);
        f(format!("faixa.{i}.max"), b.faixas[i].1);
    }
    for (j, s) in b.saidas.iter().enumerate() {
        f(format!("saida.{j}.central"), s.central);
        f(format!("saida.{j}.media"), s.resumo.media);
        f(format!("saida.{j}.desvio"), s.resumo.desvio);
        f(format!("saida.{j}.minimo"), s.resumo.minimo);
        f(format!("saida.{j}.maximo"), s.resumo.maximo);
        for (k, p) in s.resumo.percentis.iter().enumerate() {
            f(format!("saida.{j}.percentil.{k}"), *p);
        }
        f(format!("saida.{j}.histograma.min"), s.histograma.0);
        f(format!("saida.{j}.histograma.max"), s.histograma.1);
    }
    f("gum.central".into(), b.gum.central);
    f("gum.incerteza_combinada".into(), b.gum.incerteza_combinada);
    for (i, l) in b.gum.linhas.iter().enumerate() {
        f(format!("gum.{i}.incerteza"), l.incerteza);
        // ausente = NaN (nenhum Z válido é NaN)
        f(format!("gum.{i}.z"), l.z.unwrap_or(f64::NAN));
    }
    for (k, w) in b.viradas.iter().enumerate() {
        f(format!("virada.{k}.valor"), w.valor.unwrap_or(f64::NAN));
    }
    let mut u = |nome: String, x: u64| v.push((nome, Numero::U(x)));
    u("n".into(), b.n.into());
    u("validas".into(), b.validas.into());
    for (j, s) in b.saidas.iter().enumerate() {
        for (k, c) in s.histograma.2.iter().enumerate() {
            u(format!("saida.{j}.histograma.{k}"), (*c).into());
        }
    }
    for (k, q) in b.probabilidades.iter().enumerate() {
        u(format!("probabilidade.{k}.favoraveis"), q.favoraveis.into());
        u(format!("probabilidade.{k}.validas"), q.validas.into());
    }
    for (k, w) in b.viradas.iter().enumerate() {
        u(format!("virada.{k}.condicao"), w.condicao as u64);
        u(format!("virada.{k}.entrada"), w.entrada as u64);
        u(format!("virada.{k}.estado"), match w.estado {
            EstadoVirada::NaFaixa => 0,
            EstadoVirada::ForaDaFaixa => 1,
            EstadoVirada::NaoVira => 2,
        });
    }
    for (c, n) in &b.falhas {
        v.push((format!("falha.{c}"), Numero::T(c.clone())));
        v.push((format!("falha.{c}.n"), Numero::U((*n).into())));
    }
    v
}

/// SHA-256 dos bytes LE dos números do `Bruto`: f64 e inteiro (como u64) em 8 bytes; código de falha em UTF-8
/// seguido de um zero.
fn hash_do_bruto(b: &Bruto) -> String {
    let mut h = Sha256::new();
    for (_, n) in numeros(b) {
        match n {
            Numero::F(x) => h.update(x.to_le_bytes()),
            Numero::U(x) => h.update(x.to_le_bytes()),
            Numero::T(t) => {
                h.update(t.as_bytes());
                h.update([0u8]);
            }
        }
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Com `N1_DESPEJO=<pasta>` no ambiente, grava os números do `Bruto` em texto (`nome<TAB>valor`), para a
/// conferência por fora (o script do relato refaz a conta em Python e compara número a número).
fn despejar(nome: &str, b: &Bruto) {
    let Ok(pasta) = std::env::var("N1_DESPEJO") else {
        return;
    };
    let mut texto = String::new();
    for (rotulo, n) in numeros(b) {
        let valor = match n {
            Numero::F(x) => format!("{x:?}"),
            Numero::U(x) => x.to_string(),
            Numero::T(t) => t,
        };
        texto.push_str(&format!("{rotulo}\t{valor}\n"));
    }
    std::fs::write(std::path::Path::new(&pasta).join(format!("{nome}.txt")), texto).unwrap();
}

/// Aceite 12: o hash de todos os números do `Bruto` da configuração de ouro, gravado aqui (Linux x86-64,
/// 25/11/2026); duas chamadas dão o mesmo `Bruto`. Falta rodar no Windows (fecho, L8).
#[test]
fn teste_de_ouro() {
    let p = problema_de_ouro(20_261_125);
    let condicoes = [maior(0, 22.0)];
    let b = resolver(&pedido(&p, 20_000, &condicoes, 0)).unwrap();
    despejar("ouro", &b);
    // o que a configuração exercita
    assert_eq!((b.n, b.validas, b.falhas.len()), (20_000, 20_000, 0));
    assert_eq!((b.saidas.len(), b.saidas[0].histograma.2.len(), b.viradas.len()), (2, CLASSES_HISTOGRAMA, 3));
    assert!(b.viradas.iter().all(|v| v.estado == EstadoVirada::NaFaixa));
    assert!(b.probabilidades[0].favoraveis > 5_000 && b.probabilidades[0].favoraveis < 15_000);
    // o caso central: d = 91/3 m, μ = 0,75, v_f = 20 km/h
    let central = ((20.0 / 3.6f64).powi(2) + 2.0 * 9.81 * (91.0 / 3.0) * 0.75).sqrt();
    assert!(perto(b.saidas[0].central, central, 1e-14) && perto(b.gum.central, central, 1e-14));
    // alguns números em claro (os mesmos da conferência por fora, em Python puro: iguais bit a bit)
    let r = &b.saidas[0].resumo;
    assert!((r.media - 21.855_120).abs() < 5e-7 && (r.desvio - 0.565_674).abs() < 5e-7, "{} {}", r.media, r.desvio);
    assert!((r.percentis[0] - 20.787_777).abs() < 5e-7 && (r.percentis[6] - 22.968_670).abs() < 5e-7);
    assert!((b.gum.incerteza_combinada - 0.565_060).abs() < 5e-7);
    assert_eq!((b.probabilidades[0].favoraveis, b.probabilidades[0].validas), (8025, 20_000));
    for (v, esperado) in b.viradas.iter().zip([30.794_142, 0.761_394, 22.087_988]) {
        assert!((v.valor.unwrap() - esperado).abs() < 5e-7, "{v:?}");
    }
    assert_eq!(hash_do_bruto(&b), OURO_HASH, "{}", hash_do_bruto(&b));
    // de novo, do zero: o mesmo `Bruto`
    let de_novo = resolver(&pedido(&problema_de_ouro(20_261_125), 20_000, &condicoes, 0)).unwrap();
    assert_eq!(b, de_novo);
    // e o hash enxerga um bit: outra semente, outro N
    let outra = resolver(&pedido(&problema_de_ouro(20_261_126), 20_000, &condicoes, 0)).unwrap();
    assert_ne!(hash_do_bruto(&outra), OURO_HASH);
}

/// O mesmo para a configuração encadeada (fixa, truncada, rampa, origem).
#[test]
fn teste_de_ouro_encadeado() {
    let p = problema_de_ouro_encadeado();
    let condicoes = [CondicaoSi { saida: 0, operador: Operador::MaiorIgual, valor: 30.0 }, CondicaoSi { saida: 1, operador: Operador::Menor, valor: 0.72 }];
    let b = resolver(&pedido(&p, 20_000, &condicoes, 0)).unwrap();
    despejar("ouro-encadeado", &b);
    assert_eq!((b.n, b.validas, b.falhas.len(), b.viradas.len(), b.probabilidades.len()), (20_000, 20_000, 0, 8, 2));
    // a entrada fixa não tem linha no balanço; as outras três têm
    assert_eq!(b.gum.linhas.iter().map(|l| l.z.is_some()).collect::<Vec<_>>(), [false, true, true, true]);
    // a rampa volta em %: a faixa é a digitada
    assert_eq!(b.faixas[2], (-3.0, -1.0));
    // em claro (também iguais aos da conferência em Python): centro, Monte Carlo, faixa da encadeada, contagens
    let r = &b.saidas[0].resumo;
    assert!((b.saidas[0].central - 29.536_108).abs() < 5e-7 && (r.media - 29.543_087).abs() < 5e-7 && (r.desvio - 0.600_212).abs() < 5e-7);
    assert!((b.faixas[3].0 - 20.794_496).abs() < 5e-7 && (b.faixas[3].1 - 22.965_867).abs() < 5e-7);
    assert!((b.gum.incerteza_combinada - 0.599_639).abs() < 5e-7);
    assert_eq!((b.probabilidades[0].favoraveis, b.probabilidades[1].favoraveis), (4495, 8217));
    assert_eq!(hash_do_bruto(&b), OURO_ENCADEADO_HASH, "{}", hash_do_bruto(&b));
    let de_novo = resolver(&pedido(&problema_de_ouro_encadeado(), 20_000, &condicoes, 0)).unwrap();
    assert_eq!(b, de_novo);
}

const OURO_HASH: &str = "994a1101e5a85d42d8fe0b77a1b513d13bc890255fc609927a875e4a09831813";
const OURO_ENCADEADO_HASH: &str = "9b49ae960810250541fc2c813120fbd4cc689a71170c5235b1ecb1de20028ae4";
const OURO_COM_FALHAS_HASH: &str = "61d283411f7a0c9e0730936351911ab351232ff2f08670a354362ff23238345c";

/// Terceira configuração de ouro (da revisão), com o que as outras duas não exercitam: falhas de domínio e de
/// modelo (3,2 % das iterações), entrada fixa em %, ângulo em graus, normal truncada de um lado só, triangular
/// com a moda na ponta e viradas nos três estados.
fn problema_de_ouro_com_falhas() -> Problema {
    problema(
        &OURO_COMPLETO,
        99,
        vec![
            (Unidade::M, Fonte::Parametrica(truncada(30.0, 2.0, Some(27.0), None)), aberto_embaixo(0.0, 1000.0)),
            (Unidade::Adim, Fonte::Parametrica(triangular(0.46, 0.8, 0.8)), aberto_embaixo(0.0, 2.0)),
            (Unidade::Pct, Fonte::Parametrica(fixo(87.5)), aberto_embaixo(0.0, 1.0)),
            (Unidade::Grau, Fonte::Parametrica(uniforme(-26.0, -21.0)), dominio(-mat::PI / 6.0, mat::PI / 6.0)),
            (Unidade::KmH, Fonte::Parametrica(normal(7.0, 3.0)), dominio(0.0, 100.0)),
        ],
    )
}

/// Os números em claro são os da conferência por fora da revisão (Python puro, escrito do contrato: iguais bit
/// a bit ao `Bruto`). Falta rodar no Windows (fecho, L8).
#[test]
fn teste_de_ouro_com_falhas() {
    use EstadoVirada::{ForaDaFaixa as Fora, NaFaixa as Dentro, NaoVira as Nao};
    let p = problema_de_ouro_com_falhas();
    let condicoes = [CondicaoSi { saida: 0, operador: Operador::MenorIgual, valor: 9.0 }, maior(1, 0.2), maior(0, 1000.0)];
    let b = resolver(&pedido(&p, 20_000, &condicoes, 0)).unwrap();
    despejar("ouro-com-falhas", &b);
    // 206 iterações com v_f < 0 e 435 com f ≤ 0
    assert_eq!(b.falhas, vec![(falha::ENTRADA_FORA_DO_DOMINIO.to_string(), 206), (falha::ARRASTO_NAO_POSITIVO.to_string(), 435)]);
    assert_eq!((b.n, b.validas), (20_000, 19_359));
    // η = 87,5 % entra como 0,875; θ em graus volta em graus
    assert_eq!((b.centrais[2], b.centrais_si[2], b.centrais[3], b.faixas[3]), (87.5, 0.875, -23.5, (-26.0, -21.0)));
    let r = &b.saidas[0].resumo;
    assert!((b.saidas[0].central - 9.706_961).abs() < 5e-7 && (r.media - 9.566_940).abs() < 5e-7 && (r.desvio - 2.288_866).abs() < 5e-7);
    assert!((r.percentis[0] - 4.147_025).abs() < 5e-7 && (r.percentis[6] - 12.863_323).abs() < 5e-7);
    assert!((b.gum.incerteza_combinada - 2.224_450).abs() < 5e-7);
    assert_eq!(b.probabilidades.iter().map(|q| (q.favoraveis, q.validas)).collect::<Vec<_>>(), [(6713, 19_359), (5545, 19_359), (0, 19_359)]);
    let estados: Vec<EstadoVirada> = b.viradas.iter().map(|w| w.estado).collect();
    assert_eq!(estados, [Fora, Dentro, Fora, Dentro, Nao, Nao, Dentro, Fora, Dentro, Nao, Nao, Nao, Nao, Nao, Nao]);
    assert_eq!(hash_do_bruto(&b), OURO_COM_FALHAS_HASH, "{}", hash_do_bruto(&b));
    let de_novo = resolver(&pedido(&problema_de_ouro_com_falhas(), 20_000, &condicoes, 0)).unwrap();
    assert_eq!(b, de_novo);
}

/// Cálculo sem incerteza: entradas fixas, cada uma na sua unidade (m, %, km/h). O laço converte a entrada fixa
/// para o SI como o centro, toda iteração dá o caso central e o resumo sai exato (média = central, desvio = 0): é
/// por `desvio = 0` que a montagem reconhece a saída sem incerteza. E as quatro comparações de uma condição, com
/// o limite no próprio valor.
#[test]
fn calculo_sem_incerteza_da_o_caso_central_exato() {
    let p = problema(
        &OURO,
        41,
        vec![
            (Unidade::M, Fonte::Parametrica(fixo(63.0)), aberto_embaixo(0.0, 1000.0)),
            (Unidade::Pct, Fonte::Parametrica(fixo(80.0)), aberto_embaixo(0.0, 2.0)),
            (Unidade::KmH, Fonte::Parametrica(fixo(36.0)), dominio(0.0, 100.0)),
        ],
    );
    // 80 % = 0,8; 36 km/h = 10 m/s: v = √(10² + 2·9,81·63·0,8)
    let v = gum::propagar(&p, 0).unwrap().central;
    assert!(perto(v, (100.0 + 2.0 * 9.81 * 63.0 * 0.8f64).sqrt(), 1e-15));
    let condicoes = [Operador::Maior, Operador::MaiorIgual, Operador::Menor, Operador::MenorIgual].map(|operador| CondicaoSi { saida: 0, operador, valor: v });
    let b = resolver(&pedido(&p, N_PADRAO, &condicoes, 0)).unwrap();
    assert_eq!((b.validas, b.falhas.len()), (N_PADRAO, 0));
    assert_eq!(b.centrais, [63.0, 80.0, 36.0]);
    assert_eq!(b.centrais_si, [63.0, 0.8, 36.0 / 3.6]);
    assert_eq!(b.faixas, [(63.0, 63.0), (80.0, 80.0), (36.0, 36.0)]);
    for (s, central) in b.saidas.iter().zip([v, 0.8]) {
        let r = &s.resumo;
        assert_eq!((s.central.to_bits(), r.media.to_bits(), r.desvio.to_bits()), (central.to_bits(), central.to_bits(), 0));
        assert_eq!((r.minimo, r.maximo, r.percentis), (central, central, [central; 7]));
        assert_eq!((s.histograma.0, s.histograma.1, s.histograma.2[0]), (central, central, N_PADRAO));
    }
    // sem incerteza não há balanço
    assert_eq!(b.gum.incerteza_combinada, 0.0);
    assert!(b.gum.linhas.iter().all(|l| l.z.is_none() && l.incerteza == 0.0));
    // v > v e v < v nunca; v ≥ v e v ≤ v sempre
    assert_eq!(b.probabilidades.iter().map(|q| q.favoraveis).collect::<Vec<_>>(), [0, N_PADRAO, 0, N_PADRAO]);
    // a virada de cada entrada é o valor dela, na unidade dela
    for w in &b.viradas {
        assert!(perto(w.valor.unwrap(), [63.0, 80.0, 36.0][w.entrada], 1e-9), "{w:?}");
    }

    // saída intermediária constante num cálculo com incerteza: d com incerteza e μ fixo → f = μ em toda iteração
    let p = problema(
        &OURO,
        42,
        vec![
            (Unidade::M, Fonte::Parametrica(normal(63.0, 0.5)), aberto_embaixo(0.0, 1000.0)),
            (Unidade::Adim, Fonte::Parametrica(fixo(0.8)), aberto_embaixo(0.0, 2.0)),
            (Unidade::KmH, Fonte::Parametrica(fixo(0.0)), dominio(0.0, 100.0)),
        ],
    );
    let b = resolver(&pedido(&p, 20_000, &[], 0)).unwrap();
    assert!(b.saidas[0].resumo.desvio > 0.1);
    assert_eq!((b.saidas[1].resumo.media.to_bits(), b.saidas[1].resumo.desvio.to_bits()), (0.8f64.to_bits(), 0));
}

/// O resumo que o motor guarda é o `estatistica::resumir` das válidas ordenadas, e o histograma, o delas.
#[test]
fn resumo_do_bruto_e_o_das_amostras_ordenadas() {
    let p = problema_de_ouro(20_261_125);
    let b = resolver(&pedido(&p, 5000, &[], 0)).unwrap();
    let a = simular(&p, 5000).unwrap();
    for j in 0..2 {
        let mut ys = a.saidas[j].clone();
        ys.sort_by(f64::total_cmp);
        assert_eq!(b.saidas[j].resumo, estatistica::resumir(&ys));
        assert_eq!(b.saidas[j].histograma, estatistica::histograma(&ys, CLASSES_HISTOGRAMA));
        // percentis 2,5 e 97,5 de M = 5000: y₍₁₂₅₎ e y₍₄₈₇₅₎
        assert_eq!((b.saidas[j].resumo.percentis[0], b.saidas[j].resumo.percentis[6]), (ys[124], ys[4874]));
    }
    // centrais na unidade da entrada e em SI
    assert_eq!(b.centrais, [91.0 / 3.0, 0.75, 20.0]);
    assert_eq!(b.centrais_si, [91.0 / 3.0, 0.75, 20.0 / 3.6]);
    assert_eq!(b.faixas[0], (28.0, 33.0));
    assert_eq!(b.faixas[2], (20.0 - Z_975 * 3.0, 20.0 + Z_975 * 3.0));
}
