// Testes da abertura da F3 (contrato-f3): a fixture do momentum, os dois modelos novos no registro, o motor com duas
// saídas principais e o ângulo desenrolado, e o que prova que os modelos da F0 à F2 não mudam. Dono: abertura da F3.
use std::path::Path;

use crate::models::reconstrucao::*;
use crate::reconstrucao::biblioteca;
use crate::reconstrucao::calculo::{self, Contexto, PedidoCalculo};
use crate::reconstrucao::mat;
use crate::reconstrucao::modelo::{ContextoAvisos, Falha, Forma, Modelo};
use crate::reconstrucao::modelos::{self, evitabilidade, frenagem, momentum_colinear as col, momentum_plano as pl, trechos};
use crate::reconstrucao::motor;

fn raiz() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/reconstrucao")
}

fn ler(nome: &str) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(raiz().join(nome)).unwrap()).unwrap()
}

fn ctx() -> Contexto<'static> {
    Contexto { biblioteca: biblioteca::biblioteca(), versao_sicro: "6.4.0" }
}

fn doc() -> CalculoDoc {
    serde_json::from_value(ler("f3-momentum-forma.json")).unwrap()
}

/// A fixture de forma da F3 (Gloekler 2022 com incerteza): ida e volta igual, ordem canônica do modelo, histograma,
/// GUM e balanço nas duas principais e em nenhuma outra, documento válido para o modelo e `esquema` 1.
#[test]
fn fixture_do_momentum_ida_e_volta() {
    let v = ler("f3-momentum-forma.json");
    let d: CalculoDoc = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&d).unwrap(), v);
    assert_eq!((d.esquema, d.modelo_id.as_str(), d.modelo_versao), (1, pl::ID, 1));
    let desc = pl::MomentumPlanoV1.descricao();
    let forma = Forma::nova(&desc, &[]).unwrap();
    let base = &d.resultado.as_ref().unwrap().cenarios[0];
    let pares = |v: &[(String, u32)]| v.to_vec();
    assert_eq!(base.entradas.iter().map(|e| (e.chave.clone(), e.item)).collect::<Vec<_>>(), pares(forma.entradas()));
    assert_eq!(base.saidas.iter().map(|s| (s.chave.clone(), s.item)).collect::<Vec<_>>(), pares(forma.saidas()));
    for (j, s) in base.saidas.iter().enumerate() {
        let principal = j == pl::Y_V1 || j == pl::Y_V2;
        assert_eq!((s.histograma.is_some(), s.gum.is_some(), !s.balanco.is_empty()), (principal, principal, principal), "{} {}", s.chave, s.item);
    }
    let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
    assert!(calculo::validar(&p, &ctx()).is_empty(), "{:?}", calculo::validar(&p, &ctx()));
}

/// Os dois modelos no registro, no fim; posições das constantes = ordem canônica; pergunta, conclusão, grupo fixo
/// de dois veículos; os publicados continuam na versão 1.
#[test]
fn modelos_registrados_e_posicoes() {
    let ids: Vec<String> = modelos::registro().iter().map(|m| m.descricao().id).collect();
    // CONTRATO: M-F4-6: a F4 acrescenta dois modelos depois destes (os cinco primeiros não mudam)
    assert_eq!(ids[..5], [frenagem::ID, trechos::ID, evitabilidade::ID, pl::ID, col::ID]);
    for id in [frenagem::ID, trechos::ID, evitabilidade::ID, pl::ID, col::ID] {
        assert_eq!(modelos::atual(id).unwrap().descricao().versao, 1, "{id}");
    }
    let d = modelos::achar(pl::ID, 1).unwrap().descricao();
    assert_eq!((d.pergunta.as_str(), d.conclusao), ("velocidade", TipoConclusao::Momentum));
    assert_eq!((d.grupos[0].chave.as_str(), d.grupos[0].min, d.grupos[0].max), (pl::GRUPO, 2, 2));
    let f = Forma::nova(&d, &[]).unwrap();
    let x = [("theta_2", 0, pl::X_THETA2), ("m", 0, pl::X_M1), ("phi", 0, pl::X_PHI1), ("v_s", 0, pl::X_VS1), ("m", 1, pl::X_M2), ("phi", 1, pl::X_PHI2), ("v_s", 1, pl::X_VS2)];
    for (c, i, pos) in x {
        assert_eq!(f.entrada(c, i), Some(pos), "{c} {i}");
    }
    let y = [("ec", 0, pl::Y_EC), ("v", 0, pl::Y_V1), ("dv", 0, pl::Y_DV1), ("pdof", 0, pl::Y_PDOF1), ("v", 1, pl::Y_V2), ("dv", 1, pl::Y_DV2), ("pdof", 1, pl::Y_PDOF2)];
    for (c, i, pos) in y {
        assert_eq!(f.saida(c, i), Some(pos), "{c} {i}");
    }
    assert!(Forma::nova(&d, &[(pl::GRUPO, 3)]).is_err() && Forma::nova(&d, &[(pl::GRUPO, 1)]).is_err());

    let d = modelos::achar(col::ID, 1).unwrap().descricao();
    assert_eq!((d.pergunta.as_str(), d.conclusao), ("velocidade", TipoConclusao::ValorComIntervalo));
    let f = Forma::nova(&d, &[]).unwrap();
    for (c, i, pos) in [("v_2", 0, col::X_V2), ("m", 0, col::X_M1), ("v_s", 0, col::X_VS1), ("m", 1, col::X_M2), ("v_s", 1, col::X_VS2)] {
        assert_eq!(f.entrada(c, i), Some(pos), "{c} {i}");
    }
    for (c, i, pos) in [("v_1", 0, col::Y_V1), ("ec", 0, col::Y_EC), ("dv", 0, col::Y_DV1), ("dv", 1, col::Y_DV2)] {
        assert_eq!(f.saida(c, i), Some(pos), "{c} {i}");
    }
    let v2 = d.entradas.iter().find(|e| e.chave == "v_2").unwrap();
    assert_eq!(v2.premissa.as_deref(), Some(col::PREMISSA_PARADO));
}

/// Bits da F0 à F2: nenhum modelo publicado tem saída de ângulo (o desenrolar do motor não as alcança) e todos
/// têm uma só posição principal (`gum_das_saidas` com lista vazia: o `montar` da F0).
#[test]
fn modelos_antigos_com_uma_principal_e_sem_angulo() {
    for id in [frenagem::ID, trechos::ID, evitabilidade::ID] {
        let d = modelos::atual(id).unwrap().descricao();
        assert!(d.saidas.iter().all(|s| s.grandeza != Grandeza::Angulo), "{id}");
        for n in 1..=d.grupos.first().map_or(1, |g| g.max) {
            let itens: Vec<(&str, u32)> = d.grupos.iter().map(|g| (g.chave.as_str(), n)).collect();
            let f = Forma::nova(&d, &itens).unwrap();
            assert_eq!(calculo::posicoes_principais(&d, &f).len(), 1, "{id} com {n}");
        }
    }
    let d = pl::MomentumPlanoV1.descricao();
    assert_eq!(calculo::posicoes_principais(&d, &Forma::nova(&d, &[]).unwrap()), vec![pl::Y_V1, pl::Y_V2]);
}

#[test]
fn desenrolar_em_torno_do_central() {
    let pi = mat::PI;
    let mut ys = [pi - 0.1, -pi + 0.05, 0.3, -pi, pi];
    motor::desenrolar(&mut ys, pi);
    let esperado = [pi - 0.1, pi + 0.05, 0.3, pi, pi];
    for (y, e) in ys.iter().zip(esperado) {
        assert!((y - e).abs() < 1e-12, "{y} × {e}");
    }
    // perto de 0 nada muda, bit a bit
    let mut zs = [0.25, -0.5, 1.0];
    motor::desenrolar(&mut zs, 0.1);
    assert_eq!(zs.map(f64::to_bits), [0.25_f64, -0.5, 1.0].map(f64::to_bits));
}

#[test]
fn destaque_e_saidas_principais_do_momentum() {
    let d = doc();
    let desc = pl::MomentumPlanoV1.descricao();
    let r = d.resultado.unwrap();
    let base = calculo::cenario_base(&r).unwrap();
    let p: Vec<(&str, u32)> = calculo::saidas_principais(base, &desc).iter().map(|s| (s.chave.as_str(), s.item)).collect();
    assert_eq!(p, [("v", 0), ("v", 1)]);
    assert_eq!(calculo::destaque(&r, &desc).as_deref(), Some("108,6 km/h · 65,7 km/h"));
    // a primeira principal é a de antes (`saida_principal`)
    assert_eq!(calculo::saida_principal(base, &desc).map(|s| (s.chave.as_str(), s.item)), Some(("v", 0)));
}

// ---------------------------------------------------------------- motor com duas principais (modelo de teste)

/// Dois itens; `y` (principal, por item) = 2·x do item; `a` (ângulo, fora de grupo) = π + 0,01·(x₁ − 10), dobrado
/// para (−π, π]: com x₁ em torno de 10, metade das iterações cai do outro lado de ±π.
struct DuasPrincipais;

impl Modelo for DuasPrincipais {
    fn descricao(&self) -> DescricaoModelo {
        let mut d = pl::MomentumPlanoV1.descricao();
        d.id = "teste_duas_principais".into();
        d.conclusao = TipoConclusao::ValorComIntervalo;
        d.entradas = vec![DescricaoEntrada {
            chave: "x".into(),
            simbolo: "x".into(),
            rotulo: "X".into(),
            grandeza: Grandeza::Comprimento,
            unidades: vec![Unidade::M],
            dominio: Dominio { min: -1000.0, max: 1000.0, min_aberto: false, max_aberto: false },
            padrao: None,
            biblioteca: vec![],
            procedencias: vec![TipoProcedencia::Informado],
            incerteza_esperada: IncertezaEsperada::Nunca,
            premissa: None,
            grupo: Some(pl::GRUPO.into()),
        }];
        let s = |chave: &str, g: Grandeza, u: Unidade, papel: PapelSaida, grupo: Option<&str>| DescricaoSaida {
            chave: chave.into(),
            simbolo: chave.into(),
            rotulo: chave.into(),
            grandeza: g,
            unidade: u,
            papel,
            natureza: NaturezaSaida::Estimativa,
            frase: chave.into(),
            grupo: grupo.map(Into::into),
        };
        d.saidas = vec![s("y", Grandeza::Comprimento, Unidade::M, PapelSaida::Principal, Some(pl::GRUPO)), s("a", Grandeza::Angulo, Unidade::Grau, PapelSaida::Intermediaria, None)];
        d
    }
    // forma: entradas x₀ (0), x₁ (1); saídas a (0), y₀ (1), y₁ (2)
    fn avaliar(&self, _forma: &Forma, x: &[f64], y: &mut [f64]) -> Result<(), Falha> {
        let mut a = mat::PI + 0.01 * (x[1] - 10.0);
        if a > mat::PI {
            a -= 2.0 * mat::PI;
        }
        y[0] = a;
        y[1] = 2.0 * x[0];
        y[2] = 2.0 * x[1];
        Ok(())
    }
    fn memoria(&self, _forma: &Forma, _x: &[f64], _casas: &[i32]) -> Result<Vec<PassoMemoria>, Falha> {
        Ok(Vec::new())
    }
    fn avisos(&self, _forma: &Forma, _ctx: &ContextoAvisos) -> Vec<Aviso> {
        Vec::new()
    }
}

static DUAS: DuasPrincipais = DuasPrincipais;

fn achar_duas(id: &str, _versao: u32) -> Option<&'static dyn Modelo> {
    (id == "teste_duas_principais").then_some(&DUAS as &'static dyn Modelo)
}

fn entrada_x(item: u32, min: f64, max: f64) -> EntradaVinculada {
    EntradaVinculada {
        chave: "x".into(),
        item,
        unidade: Unidade::M,
        distribuicao: Distribuicao::Uniforme { min, max },
        procedencia: Procedencia::Informado(ProcInformado { fonte: "teste".into() }),
    }
}

/// As duas principais saem com histograma, GUM e balanço; o GUM da segunda é o de `motor::gum_das_saidas` (y₁ = 2·x₁:
/// u_c = 2·u(x₁)); a saída de ângulo sai contínua em torno do central (π), sem o salto de 2π.
#[test]
fn motor_com_duas_principais_e_angulo_desenrolado() {
    let entradas = [entrada_x(0, 1.0, 3.0), entrada_x(1, 0.0, 20.0)];
    let config = ConfigCalculo { n: 20_000, semente: 7, condicoes: vec![], correlacoes: vec![] };
    let p = PedidoCalculo { modelo_id: "teste_duas_principais", modelo_versao: 1, entradas: &entradas, cenarios: &[], config: &config };
    let c = calculo::calcular_com(&p, &ctx(), achar_duas, motor::resolver).unwrap();
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    let r = c.resultado.unwrap();
    let base = &r.cenarios[0];
    let (y0, y1, a) = (&base.saidas[1], &base.saidas[2], &base.saidas[0]);
    assert_eq!((y0.chave.as_str(), y0.item, y1.chave.as_str(), y1.item), ("y", 0, "y", 1));
    for s in [y0, y1] {
        assert!(s.histograma.is_some() && s.gum.is_some() && s.balanco.len() == 2, "{} {}", s.chave, s.item);
    }
    assert!(a.gum.is_none() && a.balanco.is_empty() && a.histograma.is_none());
    // u(x₁) da uniforme de 0 a 20 = 20/√12; y₁ = 2·x₁
    let u1 = 2.0 * 20.0 / mat::raiz(12.0);
    assert!((y1.gum.as_ref().unwrap().incerteza_combinada.v - u1).abs() < 1e-9 * u1);
    // o balanço de y₁ só tem a contribuição de x₁; o de y₀, só a de x₀
    assert_eq!(y1.balanco.iter().map(|l| l.fracao).collect::<Vec<_>>(), [0.0, 1.0]);
    assert_eq!(y0.balanco.iter().map(|l| l.fracao).collect::<Vec<_>>(), [1.0, 0.0]);
    // ângulo: central 180°, todas as iterações em 180° ± 5,8° (0,1 rad), nenhuma perto de −180°
    assert!((a.central.v - 180.0).abs() < 1e-9 && a.minimo.v > 174.0 && a.maximo.v < 186.0, "{:?} {:?} {:?}", a.central, a.minimo, a.maximo);
    assert!(a.percentis.p2_5.v < 180.0 && a.percentis.p97_5.v > 180.0);
}

// ---------------------------------------------------------------- emenda da crítica da F3

/// P-F3-6 fechada: condição sobre saída de ângulo é recusada (`config_invalida`), porque o ponto de virada olharia o
/// valor não desenrolado; a mesma condição sobre uma saída que não é ângulo calcula.
#[test]
fn condicao_sobre_angulo_recusada() {
    let entradas = [entrada_x(0, 1.0, 3.0), entrada_x(1, 0.0, 20.0)];
    let cond = |saida: &str, item: u32, unidade: Unidade| Condicao { chave: "c".into(), saida: saida.into(), item, operador: Operador::Maior, valor: 1.0, unidade };
    let calcular = |c: Condicao| {
        let config = ConfigCalculo { n: 2_000, semente: 7, condicoes: vec![c], correlacoes: vec![] };
        let p = PedidoCalculo { modelo_id: "teste_duas_principais", modelo_versao: 1, entradas: &entradas, cenarios: &[], config: &config };
        calculo::calcular_com(&p, &ctx(), achar_duas, motor::resolver).unwrap()
    };
    let c = calcular(cond("a", 0, Unidade::Grau));
    assert_ne!(c.estado, EstadoCalculo::Calculado);
    assert!(c.problemas.iter().any(|a| a.codigo == crate::reconstrucao::avisos::codigo::CONFIG_INVALIDA), "{:?}", c.problemas);
    let c = calcular(cond("y", 1, Unidade::M));
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
}

/// O sentido da mesma grandeza nas origens (contrato-f3, (g) e (i)): pelos sinais dos coeficientes de sensibilidade
/// das entradas marcadas; a frase da F0 sem marcadas é a de sempre, com marcadas ganha a oração do sentido.
#[test]
fn sentido_da_mesma_grandeza_e_frase() {
    use crate::reconstrucao::conclusao::{self, Sentido};
    let d: CalculoDoc = serde_json::from_value(ler("calculo-forma.json")).unwrap();
    let desc = frenagem::FrenagemV1.descricao();
    let mut r = d.resultado.clone().unwrap().cenarios.remove(0);
    let antes = conclusao::frase_com(&desc, &d.entradas, &r, &[], d.config.n, 3);
    assert_eq!(conclusao::frase_com_marcadas(&desc, &d.entradas, &r, &[], d.config.n, 3, &[]), antes);
    let marcadas = [("d".to_string(), 0), ("mu".to_string(), 0)];
    let j = r.saidas.iter().position(|s| s.histograma.is_some()).unwrap();
    fn sinais(s: &mut ResultadoSaida, a: f64, b: f64) {
        for l in s.balanco.iter_mut() {
            match l.chave.as_str() {
                "d" => l.sensibilidade = Some(a),
                "mu" => l.sensibilidade = Some(b),
                _ => {}
            }
        }
    }
    sinais(&mut r.saidas[j], 2.0, 30.0);
    assert_eq!(conclusao::sentido_mesma_grandeza(&r.saidas[j], &marcadas), Some(Sentido::Estreito));
    assert_eq!(conclusao::sentido_mesma_grandeza(&r.saidas[j], &marcadas[..1]), None);
    let f = conclusao::frase_com_marcadas(&desc, &d.entradas, &r, &[], d.config.n, 3, &marcadas);
    assert_eq!(f, format!("{antes}{}o intervalo fica mais estreito que o correto (incerteza subestimada).", conclusao::PREFIXO_MESMA_GRANDEZA));
    sinais(&mut r.saidas[j], -2.0, 30.0);
    assert_eq!(conclusao::sentido_mesma_grandeza(&r.saidas[j], &marcadas), Some(Sentido::Largo));
    sinais(&mut r.saidas[j], -2.0, -30.0);
    assert_eq!(conclusao::sentido_mesma_grandeza(&r.saidas[j], &marcadas), Some(Sentido::Estreito));
    sinais(&mut r.saidas[j], 0.0, -30.0);
    assert_eq!(conclusao::sentido_mesma_grandeza(&r.saidas[j], &marcadas), None);
    // três marcadas com sinais misturados
    let g = r.saidas[j].balanco.iter().find(|l| l.chave != "d" && l.chave != "mu").map(|l| (l.chave.clone(), l.item)).unwrap();
    for l in r.saidas[j].balanco.iter_mut() {
        l.sensibilidade = Some(if l.chave == "d" { -1.0 } else { 1.0 });
    }
    let tres = [marcadas[0].clone(), marcadas[1].clone(), g];
    assert_eq!(conclusao::sentido_mesma_grandeza(&r.saidas[j], &tres), Some(Sentido::Indeterminado));
}

/// Fecho da F3 (L6): a fixture é o documento de forma (G1 com incerteza) com o resultado que o motor dá para ele
/// (números de verdade, memória com os passos de entrada e os sete do modelo). Para regravar depois de uma mudança
/// aprovada: `SICRO_RECONSTRUCAO_GRAVAR=1`.
#[test]
fn fixture_do_momentum_com_o_resultado_do_motor() {
    let mut d = doc();
    let calcular = |d: &CalculoDoc| {
        let p = PedidoCalculo { modelo_id: &d.modelo_id, modelo_versao: d.modelo_versao, entradas: &d.entradas, cenarios: &d.cenarios, config: &d.config };
        calculo::calcular(&p, &ctx()).unwrap()
    };
    if std::env::var("SICRO_RECONSTRUCAO_GRAVAR").is_ok() {
        d.resultado = calcular(&d).resultado;
        std::fs::write(raiz().join("f3-momentum-forma.json"), serde_json::to_string_pretty(&d).unwrap() + "\n").unwrap();
        d = doc();
    }
    let c = calcular(&d);
    assert_eq!(c.estado, EstadoCalculo::Calculado, "{:?}", c.problemas);
    assert_eq!(d.resultado.as_ref(), c.resultado.as_ref());
    let base = &d.resultado.as_ref().unwrap().cenarios[0];
    // dois passos por v_s (normal informada em km/h: central e conversão) e os sete do modelo
    assert_eq!(base.memoria.len(), 2 * 2 + 7);
    let simbolos: Vec<&str> = base.memoria.iter().skip(4).map(|p| p.simbolo.as_str()).collect();
    assert_eq!(simbolos.len(), 7, "{simbolos:?}");
}

/// Fecho F3 (pendência 5): o ΔV dos dois modelos de momentum não é oferecido nem aceito como origem; as velocidades no
/// impacto continuam (colisões em sequência). A lista de saídas da fixture vai para `f3-saidas-encadeaveis.json`, que
/// o teste da tela usa no seletor (regravar com `SICRO_RECONSTRUCAO_GRAVAR=1`).
#[test]
fn delta_v_nao_e_origem() {
    use crate::reconstrucao::ponte;
    use chrono::TimeZone;
    let d = doc();
    let lista = ponte::saidas_de(&d);
    let chaves: Vec<(&str, u32)> = lista.iter().map(|s| (s.saida.as_str(), s.item)).collect();
    assert_eq!(chaves, [("ec", 0), ("v", 0), ("pdof", 0), ("v", 1), ("pdof", 1)]);
    let agora = chrono::Utc.with_ymd_and_hms(2026, 11, 27, 12, 0, 0).unwrap();
    for item in [0, 1] {
        let erro = ponte::de_calculo(&d, "dv", item, agora).unwrap_err().to_string();
        assert_eq!(erro, "validation error: procedencia_invalida: dv");
        assert!(ponte::de_calculo(&d, "v", item, agora).is_ok());
    }
    for id in [pl::ID, col::ID] {
        assert!(!ponte::encadeavel(id, "dv"), "{id}");
    }
    assert!(ponte::encadeavel(col::ID, "v_1") && ponte::encadeavel(pl::ID, "v"));
    for id in [frenagem::ID, trechos::ID, evitabilidade::ID] {
        for s in modelos::achar(id, 1).unwrap().descricao().saidas {
            assert!(ponte::encadeavel(id, &s.chave), "{id} {}", s.chave);
        }
    }
    let arquivo = raiz().join("f3-saidas-encadeaveis.json");
    if std::env::var("SICRO_RECONSTRUCAO_GRAVAR").is_ok() {
        std::fs::write(&arquivo, serde_json::to_string_pretty(&lista).unwrap() + "\n").unwrap();
    }
    assert_eq!(serde_json::to_value(&lista).unwrap(), ler("f3-saidas-encadeaveis.json"));
}
