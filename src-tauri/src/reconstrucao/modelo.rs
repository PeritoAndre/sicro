//! Modelo de cálculo: descrição, função pura de avaliação em SI, memória e regras de validade. Registro estático
//! em `modelos`. Modelo publicado é imutável: mudança de comportamento = versão nova. Contrato, (c). Dono: abertura.

use crate::error::Result;
use crate::models::reconstrucao::{Aviso, DescricaoModelo, PassoMemoria};

use super::avisos::{self, codigo};

/// Simulação fora do domínio do modelo; o código é um de `avisos::falha`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Falha(pub &'static str);

/// Ordem canônica das entradas e saídas de um cálculo: primeiro as fora de grupo, na ordem da descrição; depois,
/// para cada grupo (ordem da descrição) e cada item (0, 1, …), as do grupo na ordem da descrição.
#[derive(Debug, Clone, PartialEq)]
pub struct Forma {
    entradas: Vec<(String, u32)>,
    saidas: Vec<(String, u32)>,
    itens: Vec<(String, u32)>,
}

impl Forma {
    /// Forma do modelo com `itens` em cada grupo repetível (grupo ausente da lista = `min` do grupo).
    /// Erro `entrada_invalida` se a contagem sai de `min..=max` ou cita grupo que o modelo não tem.
    pub fn nova(d: &DescricaoModelo, itens: &[(&str, u32)]) -> Result<Forma> {
        for (g, _) in itens {
            if !d.grupos.iter().any(|x| x.chave == *g) {
                return Err(avisos::erro(codigo::ENTRADA_INVALIDA, &format!("grupo {g}")));
            }
        }
        let mut contagem = Vec::with_capacity(d.grupos.len());
        for g in &d.grupos {
            let n = itens.iter().find(|(c, _)| *c == g.chave).map_or(g.min, |(_, n)| *n);
            if n < g.min || n > g.max {
                return Err(avisos::erro(codigo::ENTRADA_INVALIDA, &format!("grupo {}: {n} itens", g.chave)));
            }
            contagem.push((g.chave.clone(), n));
        }
        let expandir = |nomes: Vec<(&str, Option<&str>)>| -> Vec<(String, u32)> {
            let mut v: Vec<(String, u32)> = nomes.iter().filter(|(_, g)| g.is_none()).map(|(c, _)| (c.to_string(), 0)).collect();
            for (g, n) in &contagem {
                for item in 0..*n {
                    v.extend(nomes.iter().filter(|(_, x)| *x == Some(g.as_str())).map(|(c, _)| (c.to_string(), item)));
                }
            }
            v
        };
        Ok(Forma {
            entradas: expandir(d.entradas.iter().map(|e| (e.chave.as_str(), e.grupo.as_deref())).collect()),
            saidas: expandir(d.saidas.iter().map(|s| (s.chave.as_str(), s.grupo.as_deref())).collect()),
            itens: contagem,
        })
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
            grupos: vec![DescricaoGrupo { chave: "trecho".into(), rotulo: "Trecho".into(), min: 1, max: 3 }],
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
