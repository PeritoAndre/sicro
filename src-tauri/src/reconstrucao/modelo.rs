//! Modelo de cálculo: descrição, função pura de avaliação em SI, memória e regras de validade. Registro estático
//! em `modelos`. Modelo publicado é imutável: mudança de comportamento = versão nova. Contrato, (c). Dono: abertura.

use crate::error::Result;
use crate::models::reconstrucao::{Aviso, DescricaoGrupo, DescricaoModelo, PassoMemoria};

use super::avisos::{self, codigo};

/// Simulação fora do domínio do modelo; o código é um de `avisos::falha`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Falha(pub &'static str);

/// Ordem canônica das entradas e saídas de um cálculo: primeiro as fora de grupo, na ordem da descrição; depois,
/// para cada grupo (ordem da descrição) e cada item (0, 1, …), as do grupo na ordem da descrição. Num grupo com
/// `tipos` (F1), o item só tem as entradas do tipo dele.
#[derive(Debug, Clone, PartialEq)]
pub struct Forma {
    entradas: Vec<(String, u32)>,
    saidas: Vec<(String, u32)>,
    itens: Vec<(String, u32)>,
    /// por grupo, a chave do tipo de cada item ("" no grupo sem tipos)
    tipos: Vec<(String, Vec<String>)>,
    /// por entrada (ordem canônica), a posição cujo sorteio ela usa: ela mesma, ou a primeira entrada igual a ela
    /// num item anterior do grupo (coeficiente comum, contrato-f1 (e); `calculo::forma_de` preenche)
    comuns: Vec<usize>,
}

impl Forma {
    /// Forma do modelo com `itens` em cada grupo repetível (grupo ausente da lista = `min` do grupo); todo item com
    /// todas as entradas do grupo, sem olhar os tipos (a regra da F0). Erro `entrada_invalida` se a contagem sai de
    /// `min..=max` ou cita grupo que o modelo não tem.
    pub fn nova(d: &DescricaoModelo, itens: &[(&str, u32)]) -> Result<Forma> {
        // contagem fora do grupo conferida antes de alocar
        for (g, n) in itens {
            if let Some(x) = d.grupos.iter().find(|x| x.chave == *g).filter(|x| *n > x.max) {
                return Err(avisos::erro(codigo::ENTRADA_INVALIDA, &format!("grupo {}: {n} itens", x.chave)));
            }
        }
        let com: Vec<(&str, Vec<usize>)> = itens.iter().map(|(g, n)| (*g, vec![0; if d.grupos.iter().any(|x| x.chave == *g) { *n as usize } else { 0 }])).collect();
        Forma::montar(d, &com, false)
    }

    /// Forma com o tipo de cada item (índice em `DescricaoGrupo.tipos`; ignorado no grupo sem tipos): o item só tem
    /// as entradas do tipo dele. Grupo ausente = `min` itens do primeiro tipo. Erro `entrada_invalida` também com
    /// tipo fora da lista.
    pub fn com_tipos(d: &DescricaoModelo, itens: &[(&str, Vec<usize>)]) -> Result<Forma> {
        Forma::montar(d, itens, true)
    }

    fn montar(d: &DescricaoModelo, itens: &[(&str, Vec<usize>)], por_tipo: bool) -> Result<Forma> {
        for (g, _) in itens {
            if !d.grupos.iter().any(|x| x.chave == *g) {
                return Err(avisos::erro(codigo::ENTRADA_INVALIDA, &format!("grupo {g}")));
            }
        }
        let mut contagem = Vec::with_capacity(d.grupos.len());
        let mut tipos = Vec::with_capacity(d.grupos.len());
        for g in &d.grupos {
            let lista: Vec<usize> = itens.iter().find(|(c, _)| *c == g.chave).map_or_else(|| vec![0; g.min as usize], |(_, t)| t.clone());
            let n = lista.len() as u32;
            if n < g.min || n > g.max {
                return Err(avisos::erro(codigo::ENTRADA_INVALIDA, &format!("grupo {}: {n} itens", g.chave)));
            }
            let mut chaves = Vec::with_capacity(lista.len());
            for t in &lista {
                match (g.tipos.is_empty() || !por_tipo, g.tipos.get(*t)) {
                    (true, _) => chaves.push(String::new()),
                    (false, Some(tipo)) => chaves.push(tipo.chave.clone()),
                    (false, None) => return Err(avisos::erro(codigo::ENTRADA_INVALIDA, &format!("grupo {}: tipo {t}", g.chave))),
                }
            }
            contagem.push((g.chave.clone(), n));
            tipos.push((g.chave.clone(), chaves));
        }
        // a entrada `c` do grupo `g` está no item de tipo `t` ("" = grupo sem tipos: todas)
        let no_tipo = |g: &str, t: &str, c: &str| {
            t.is_empty() || d.grupos.iter().find(|x| x.chave == g).and_then(|x| x.tipos.iter().find(|y| y.chave == t)).is_some_and(|y| y.entradas.iter().any(|e| e == c))
        };
        let expandir = |nomes: Vec<(&str, Option<&str>)>, filtrar: bool| -> Vec<(String, u32)> {
            let mut v: Vec<(String, u32)> = nomes.iter().filter(|(_, g)| g.is_none()).map(|(c, _)| (c.to_string(), 0)).collect();
            for (g, chaves) in &tipos {
                for (item, t) in chaves.iter().enumerate() {
                    v.extend(
                        nomes.iter().filter(|(c, x)| *x == Some(g.as_str()) && (!filtrar || no_tipo(g, t, c))).map(|(c, _)| (c.to_string(), item as u32)),
                    );
                }
            }
            v
        };
        let entradas = expandir(d.entradas.iter().map(|e| (e.chave.as_str(), e.grupo.as_deref())).collect(), true);
        Ok(Forma {
            comuns: (0..entradas.len()).collect(),
            entradas,
            saidas: expandir(d.saidas.iter().map(|s| (s.chave.as_str(), s.grupo.as_deref())).collect(), false),
            itens: contagem,
            tipos,
        })
    }

    /// A mesma forma com as entradas comuns: `comuns[i]` = posição cujo sorteio a entrada `i` usa. Erro
    /// `entrada_invalida` se o tamanho não bate, se aponta para frente ou para outra chave, ou se encadeia
    /// (o alvo tem de apontar para si mesmo).
    pub fn com_comuns(mut self, comuns: Vec<usize>) -> Result<Forma> {
        let ok = comuns.len() == self.entradas.len()
            && comuns.iter().enumerate().all(|(i, &j)| j <= i && self.entradas[j].0 == self.entradas[i].0 && comuns[j] == j);
        if !ok {
            return Err(avisos::erro(codigo::ENTRADA_INVALIDA, "entradas comuns"));
        }
        self.comuns = comuns;
        Ok(self)
    }

    /// Posição (na ordem canônica) cujo valor a entrada `i` usa na conta: `i`, ou a da primeira entrada igual num
    /// item anterior (coeficiente comum). `avaliar` e `memoria` leem toda entrada por aqui: `x[forma.comum(i)]`.
    pub fn comum(&self, i: usize) -> usize {
        self.comuns.get(i).copied().unwrap_or(i)
    }

    /// Chave do tipo do item no grupo; `None` se o grupo não tem tipos ou não tem o item.
    pub fn tipo(&self, grupo: &str, item: u32) -> Option<&str> {
        let (_, chaves) = self.tipos.iter().find(|(g, _)| g == grupo)?;
        chaves.get(item as usize).map(String::as_str).filter(|t| !t.is_empty())
    }

    pub fn entradas(&self) -> &[(String, u32)] {
        &self.entradas
    }

    pub fn saidas(&self) -> &[(String, u32)] {
        &self.saidas
    }

    /// Posição da entrada no vetor de valores.
    pub fn entrada(&self, chave: &str, item: u32) -> Option<usize> {
        self.entradas.iter().position(|(c, i)| c == chave && *i == item)
    }

    /// Posição da saída no vetor de saídas.
    pub fn saida(&self, chave: &str, item: u32) -> Option<usize> {
        self.saidas.iter().position(|(c, i)| c == chave && *i == item)
    }

    /// Itens do grupo (0 se o modelo não tem o grupo).
    pub fn itens(&self, grupo: &str) -> u32 {
        self.itens.iter().find(|(g, _)| g == grupo).map_or(0, |(_, n)| *n)
    }
}

/// Tipo de um item do grupo `g` (índice em `g.tipos`; 0 sem tipos): o primeiro tipo cujas entradas com padrão no
/// modelo estão todas em `presentes` (as chaves que o documento tem com aquele item); nenhum casa → o primeiro.
pub fn tipo_do_item(d: &DescricaoModelo, g: &DescricaoGrupo, presentes: &[&str]) -> usize {
    let com_padrao = |c: &String| d.entradas.iter().any(|e| &e.chave == c && e.padrao.is_some());
    g.tipos.iter().position(|t| t.entradas.iter().filter(|c| com_padrao(c)).all(|c| presentes.contains(&c.as_str()))).unwrap_or(0)
}

/// Símbolo de uma entrada ou saída no item `item` do grupo (memória de cálculo): texto com o índice do item em
/// dígito subscrito ("μ₁", "f_a₂", "v₃") e o mesmo em matemática Typst ("μ_1", "f_(a,2)", "v_3"). Fora de grupo,
/// passe `None`: o símbolo como está nos dois.
pub fn simbolo_no_item(simbolo: &str, item: Option<u32>) -> (String, String) {
    // F2: índice de mais de um caractere vai entre aspas no Typst ("v_reg" → v_"reg"; sem aspas, "unknown variable")
    let indice_typst = |i: &str| if i.chars().count() > 1 { format!("\"{i}\"") } else { i.to_string() };
    let Some(item) = item else {
        let typst = simbolo.split_once('_').map_or_else(|| simbolo.to_string(), |(base, i)| format!("{base}_{}", indice_typst(i)));
        return (simbolo.to_string(), typst);
    };
    let k = item + 1;
    let sub: String = k.to_string().chars().map(|c| char::from_u32(0x2080 + c.to_digit(10).unwrap_or(0)).unwrap_or(c)).collect();
    let typst = match simbolo.split_once('_') {
        Some((base, indice)) => format!("{base}_({},{k})", indice_typst(indice)),
        None => format!("{simbolo}_{k}"),
    };
    (format!("{simbolo}{sub}"), typst)
}

/// Rótulo de uma entrada para listas fora do bloco do grupo (o que mais pesa, pontos de virada, PDF, memória): fora
/// de grupo, o rótulo; no grupo, "<rótulo> · <rótulo do grupo> <item + 1>" ("Distância · Trecho 2").
pub fn rotulo_da_entrada(d: &DescricaoModelo, chave: &str, item: u32) -> String {
    let Some(e) = d.entradas.iter().find(|e| e.chave == chave) else { return chave.to_string() };
    com_item(d, &e.rotulo, e.grupo.as_deref(), item)
}

/// O mesmo de `rotulo_da_entrada` para uma saída.
pub fn rotulo_da_saida(d: &DescricaoModelo, chave: &str, item: u32) -> String {
    let Some(s) = d.saidas.iter().find(|s| s.chave == chave) else { return chave.to_string() };
    com_item(d, &s.rotulo, s.grupo.as_deref(), item)
}

fn com_item(d: &DescricaoModelo, rotulo: &str, grupo: Option<&str>, item: u32) -> String {
    match grupo.and_then(|g| d.grupos.iter().find(|x| x.chave == g)) {
        Some(g) => format!("{rotulo} · {} {}", g.rotulo, item + 1),
        None => rotulo.to_string(),
    }
}

/// Faixa de uma grandeza na biblioteca (SI): envoltória das entradas conferidas na fonte (`biblioteca::faixas_de`).
#[derive(Debug, Clone, PartialEq)]
pub struct FaixaBiblioteca {
    pub grandeza: String,
    pub min: f64,
    pub max: f64,
}

/// O que as regras de validade do modelo enxergam, no caso central; vetores na ordem da `Forma`.
/// `centrais[i]`: o valor central da entrada em SI (o `x` de `avaliar`); `sem_incerteza[i]`: a entrada é fixa;
/// `no_padrao[i]`: a entrada tem procedência `padrao` (está no valor padrão do modelo).
#[derive(Debug, Clone, Copy)]
pub struct ContextoAvisos<'a> {
    pub centrais: &'a [f64],
    pub sem_incerteza: &'a [bool],
    pub no_padrao: &'a [bool],
}

pub trait Modelo: Sync {
    fn descricao(&self) -> DescricaoModelo;

    /// Avalia o modelo: `x` = entradas em SI na ordem da `forma`; `y` = saídas em SI na ordem da `forma`.
    /// Função pura: os mesmos `x` dão os mesmos bits em `y`. Fora do domínio devolve a `Falha`.
    fn avaliar(&self, forma: &Forma, x: &[f64], y: &mut [f64]) -> std::result::Result<(), Falha>;

    /// Memória de cálculo do caso `x` (o central, em SI): passos com a expressão, os valores substituídos e o
    /// resultado. Números por `formato::memoria` (seis significativos); o último passo de cada saída, na unidade
    /// de exibição, com `casas[j]` decimais (`casas` na ordem das saídas da `forma`: as do resultado).
    fn memoria(&self, forma: &Forma, x: &[f64], casas: &[i32]) -> std::result::Result<Vec<PassoMemoria>, Falha>;

    /// Avisos periciais, avisos e ressalvas do modelo para o caso central (códigos do catálogo).
    fn avisos(&self, forma: &Forma, ctx: &ContextoAvisos) -> Vec<Aviso>;

    /// F4 (contrato-f4, (d)): regras que pedem a incerteza das saídas. `centrais` e `desvios` em SI, na ordem das
    /// saídas da `forma` (o caso central e o desvio do Monte Carlo). Nada por padrão: os modelos da F0 à F3 não mudam.
    fn avisos_das_saidas(&self, _forma: &Forma, _ctx: &ContextoAvisos, _centrais: &[f64], _desvios: &[f64]) -> Vec<Aviso> {
        Vec::new()
    }

    /// F5 (contrato-f5, (d)): chaves das entradas que só entram fixas (`calculo::validar_com` recusa outra distribuição
    /// com `entrada_invalida`). Nenhuma por padrão: os modelos da F0 à F4 não mudam.
    fn entradas_sem_incerteza(&self) -> &'static [&'static str] {
        &[]
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::models::reconstrucao::{
        DescricaoEntrada, DescricaoGrupo, DescricaoSaida, Dominio, Grandeza, IncertezaEsperada, NaturezaSaida, PapelSaida, TipoConclusao,
        TipoProcedencia, Unidade,
    };

    fn entrada(chave: &str, grupo: Option<&str>) -> DescricaoEntrada {
        DescricaoEntrada {
            chave: chave.into(),
            simbolo: chave.into(),
            rotulo: chave.into(),
            grandeza: Grandeza::Comprimento,
            unidades: vec![Unidade::M],
            dominio: Dominio { min: 0.0, max: 1.0, min_aberto: false, max_aberto: false },
            padrao: None,
            biblioteca: vec![],
            procedencias: vec![TipoProcedencia::Informado],
            incerteza_esperada: IncertezaEsperada::Nunca,
            premissa: None,
            grupo: grupo.map(str::to_string),
        }
    }

    fn saida(chave: &str, grupo: Option<&str>) -> DescricaoSaida {
        DescricaoSaida {
            chave: chave.into(),
            simbolo: chave.into(),
            rotulo: chave.into(),
            grandeza: Grandeza::Velocidade,
            unidade: Unidade::KmH,
            papel: PapelSaida::Principal,
            natureza: NaturezaSaida::Estimativa,
            frase: String::new(),
            grupo: grupo.map(str::to_string),
        }
    }

    /// Modelo de papel com um grupo repetível (como os trechos da F1): g, [d, mu] por trecho → v, [f] por trecho.
    fn com_grupo() -> DescricaoModelo {
        DescricaoModelo {
            id: "t".into(),
            versao: 1,
            pergunta: "velocidade".into(),
            titulo: "t".into(),
            formula: String::new(),
            formula_typst: String::new(),
            entradas: vec![entrada("d", Some("trecho")), entrada("g", None), entrada("mu", Some("trecho"))],
            grupos: vec![DescricaoGrupo { chave: "trecho".into(), rotulo: "Trecho".into(), min: 1, max: 3, tipos: vec![] }],
            saidas: vec![saida("v", None), saida("f", Some("trecho"))],
            referencias: vec![],
            conclusao: TipoConclusao::ValorComIntervalo,
        }
    }

    #[test]
    fn ordem_canonica_com_grupo_repetivel() {
        let d = com_grupo();
        let f = Forma::nova(&d, &[("trecho", 2)]).unwrap();
        let nomes: Vec<String> = f.entradas().iter().map(|(c, i)| format!("{c}{i}")).collect();
        assert_eq!(nomes, ["g0", "d0", "mu0", "d1", "mu1"]);
        let saidas: Vec<String> = f.saidas().iter().map(|(c, i)| format!("{c}{i}")).collect();
        assert_eq!(saidas, ["v0", "f0", "f1"]);
        assert_eq!((f.entrada("mu", 1), f.entrada("g", 0), f.entrada("g", 1), f.saida("f", 1)), (Some(4), Some(0), None, Some(2)));
        assert_eq!((f.itens("trecho"), f.itens("outro")), (2, 0));
        // grupo ausente da lista = mínimo
        assert_eq!(Forma::nova(&d, &[]).unwrap().entradas().len(), 3);
        for itens in [&[("trecho", 0)][..], &[("trecho", 4)], &[("outro", 1)]] {
            let e = Forma::nova(&d, itens).unwrap_err().to_string();
            assert!(e.contains(codigo::ENTRADA_INVALIDA), "{e}");
        }
    }
}
