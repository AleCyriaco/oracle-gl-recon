-- =============================================
-- Extracao CE - Cash Management (Oracle R12)
-- Extrai linhas de extratos bancarios e
-- seus lancamentos contabeis via XLA.
-- Ajuste o periodo antes de executar.
-- =============================================

SET COLSEP ','
SET PAGESIZE 0
SET TRIMSPOOL ON
SET LINESIZE 2000
SET FEEDBACK OFF
SET HEADING ON
SET WRAP OFF

SPOOL ce_entries.csv

SELECT
    csh.statement_number                                  AS statement_number,
    TO_CHAR(csh.statement_date, 'YYYY-MM-DD')             AS statement_date,
    cba.bank_account_name                                 AS bank_account,
    csl.line_number                                       AS line_number,
    csl.trx_type                                          AS trx_type,
    NVL(csl.amount, 0)                                    AS amount,
    csl.currency_code                                     AS currency,
    csl.status                                            AS status,
    TO_CHAR(csl.trx_date, 'YYYY-MM-DD')                   AS trx_date,
    TO_CHAR(xah.accounting_date, 'YYYY-MM-DD')             AS gl_date,
    gcc.segment1 || '.' || gcc.segment2 || '.' ||
    gcc.segment3 || '.' || gcc.segment4 || '.' ||
    gcc.segment5 || '.' || gcc.segment6                    AS account,
    NVL(xal.entered_dr, 0)                                AS entered_dr,
    NVL(xal.entered_cr, 0)                                AS entered_cr,
    NVL(xal.accounted_dr, 0)                              AS accounted_dr,
    NVL(xal.accounted_cr, 0)                              AS accounted_cr,
    REPLACE(REPLACE(csl.trx_text, CHR(10), ' '), ',', ';') AS description,
    csl.bank_trx_number || '|' || csl.invoice_text        AS reference,
    xal.gl_sl_link_id                                     AS gl_sl_link_id
FROM
    ce_statement_headers         csh,
    ce_statement_lines           csl,
    ce_bank_accounts             cba,
    xla_transaction_entities     xte,
    xla_ae_headers               xah,
    xla_ae_lines                 xal,
    gl_code_combinations         gcc
WHERE
    csh.statement_header_id     = csl.statement_header_id
    AND csh.bank_account_id     = cba.bank_account_id
    AND xte.source_id_int_1     = csl.statement_line_id
    AND xte.entity_code         = 'CE_BANK_STMT'
    AND xte.application_id      = 260  -- CE
    AND xah.entity_id           = xte.entity_id
    AND xah.application_id      = xte.application_id
    AND xah.accounting_entry_status_code = 'F'
    AND xal.ae_header_id        = xah.ae_header_id
    AND xal.application_id      = xah.application_id
    AND xal.code_combination_id = gcc.code_combination_id
    AND xah.period_name         BETWEEN '&period_from' AND '&period_to'
ORDER BY
    csh.statement_number,
    csl.line_number;

SPOOL OFF
