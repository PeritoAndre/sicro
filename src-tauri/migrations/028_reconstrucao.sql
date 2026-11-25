-- Reconstrução (migration 028): os cálculos de cada caso.
--
-- Uma linha por cálculo. As colunas estruturadas servem à lista (sem abrir o JSON); o documento vai nas colunas
-- *_json (tipos em src/models/reconstrucao.rs). `resultado_json` é o resultado como foi calculado: o Refazer
-- recalcula das entradas e compara com ele. Semente e número de iterações sempre gravados.

CREATE TABLE IF NOT EXISTS reconstrucao_calculos (
    id             TEXT PRIMARY KEY,              -- UUID v4
    occurrence_id  TEXT NOT NULL REFERENCES occurrences(id) ON DELETE CASCADE,
    esquema        INTEGER NOT NULL,              -- menor leitor que entende o documento
    revisao        INTEGER NOT NULL DEFAULT 1,    -- sobe a cada gravação
    titulo         TEXT NOT NULL,
    modelo_id      TEXT NOT NULL,
    modelo_versao  INTEGER NOT NULL,
    pergunta       TEXT NOT NULL,                 -- código da pergunta do modelo ('velocidade')
    estado         TEXT NOT NULL CHECK (estado IN ('incompleto', 'calculado', 'invalido')),
    destaque       TEXT,                          -- resumo pronto para a lista ("113,2 km/h · 104,1–122,3")
    pendentes      INTEGER NOT NULL DEFAULT 0,    -- avisos periciais sem ciência
    n              INTEGER NOT NULL,              -- iterações do Monte Carlo
    semente        INTEGER NOT NULL,              -- 0 .. 2^53 - 1
    entradas_json  TEXT NOT NULL DEFAULT '[]',    -- [EntradaVinculada]
    cenarios_json  TEXT NOT NULL DEFAULT '[]',    -- [Cenario]
    config_json    TEXT NOT NULL,                 -- ConfigCalculo
    ciencias_json  TEXT NOT NULL DEFAULT '[]',    -- [Ciencia]
    resultado_json TEXT,                          -- ResultadoCalculo; NULL sem resultado
    problemas_json TEXT NOT NULL DEFAULT '[]',    -- [Aviso]
    versoes_json   TEXT NOT NULL,                 -- Versoes (sem padrão: '{}' não é um Versoes)
    autor_json     TEXT NOT NULL,                 -- AutorCalculo
    criado_em      TEXT NOT NULL,                 -- RFC 3339
    atualizado_em  TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_reconstrucao_calculos_caso
    ON reconstrucao_calculos(occurrence_id, atualizado_em);
