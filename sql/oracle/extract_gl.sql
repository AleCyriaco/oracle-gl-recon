-- =============================================
-- Extracao GL - General Ledger (Oracle R12)
-- Ajuste o periodo (&period_from, &period_to) antes de executar
-- Gera CSV para importacao no PostgreSQL
-- =============================================

SET COLSEP ','
SET PAGESIZE 0
SET TRIMSPOOL ON
SET LINESIZE 2000
SET FEEDBACK OFF
SET HEADING ON
SET WRAP OFF

SPOOL gl_lines.csv

SELECT
    jeh.je_header_id                                    AS je_header_id,
    jel.je_line_num                                     AS je_line_num,
    jeb.name                                            AS batch_name,
    jeh.name                                            AS journal_name,
    jeh.period_name                                     AS period,
    TO_CHAR(jeh.default_effective_date, 'YYYY-MM-DD')   AS accounting_date,
    gcc.segment1 || '.' || gcc.segment2 || '.' ||
    gcc.segment3 || '.' || gcc.segment4 || '.' ||
    gcc.segment5 || '.' || gcc.segment6                 AS account,
    NVL(jel.entered_dr, 0)                              AS entered_dr,
    NVL(jel.entered_cr, 0)                              AS entered_cr,
    NVL(jel.accounted_dr, 0)                            AS accounted_dr,
    NVL(jel.accounted_cr, 0)                            AS accounted_cr,
    jeh.currency_code                                   AS currency,
    REPLACE(REPLACE(jel.description, CHR(10), ' '), ',', ';') AS description,
    jeh.je_source                                       AS source,
    jeh.je_category                                     AS category,
    jel.gl_sl_link_id                                   AS gl_sl_link_id,
    jel.reference_1 || '|' || jel.reference_2 || '|' ||
    jel.reference_4 || '|' || jel.reference_5           AS reference
FROM
    gl_je_batches       jeb,
    gl_je_headers       jeh,
    gl_je_lines         jel,
    gl_code_combinations gcc
WHERE
    jeb.je_batch_id       = jeh.je_batch_id
    AND jeh.je_header_id  = jel.je_header_id
    AND jel.code_combination_id = gcc.code_combination_id
    AND jeh.status        = 'P'  -- Somente lancamentos postados
    AND jeh.period_name   BETWEEN '&period_from' AND '&period_to'
ORDER BY
    jeh.period_name,
    jeh.default_effective_date,
    jeh.je_header_id,
    jel.je_line_num;

SPOOL OFF
