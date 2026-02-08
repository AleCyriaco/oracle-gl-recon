-- =============================================
-- Extracao AR - Accounts Receivable (Oracle R12)
-- Usa XLA (Subledger Accounting) para rastrear
-- lancamentos contabeis do AR ate o GL.
-- Ajuste o periodo antes de executar.
-- =============================================

SET COLSEP ','
SET PAGESIZE 0
SET TRIMSPOOL ON
SET LINESIZE 2000
SET FEEDBACK OFF
SET HEADING ON
SET WRAP OFF

SPOOL ar_entries.csv

SELECT
    rct.trx_number                                       AS trx_number,
    rtt.name                                             AS trx_type,
    TO_CHAR(rct.trx_date, 'YYYY-MM-DD')                 AS trx_date,
    hp.party_name                                        AS customer_name,
    NVL(rctl.extended_amount, 0)                         AS amount,
    rct.invoice_currency_code                            AS currency,
    TO_CHAR(xah.accounting_date, 'YYYY-MM-DD')           AS gl_date,
    gcc.segment1 || '.' || gcc.segment2 || '.' ||
    gcc.segment3 || '.' || gcc.segment4 || '.' ||
    gcc.segment5 || '.' || gcc.segment6                  AS account,
    NVL(xal.entered_dr, 0)                               AS entered_dr,
    NVL(xal.entered_cr, 0)                               AS entered_cr,
    NVL(xal.accounted_dr, 0)                             AS accounted_dr,
    NVL(xal.accounted_cr, 0)                             AS accounted_cr,
    REPLACE(REPLACE(xal.description, CHR(10), ' '), ',', ';') AS description,
    xah.ae_header_id                                     AS xla_ae_header_id,
    xal.gl_sl_link_id                                    AS gl_sl_link_id
FROM
    ra_customer_trx_all          rct,
    ra_customer_trx_lines_all    rctl,
    ra_cust_trx_types_all        rtt,
    hz_cust_accounts             hca,
    hz_parties                   hp,
    xla_transaction_entities     xte,
    xla_ae_headers               xah,
    xla_ae_lines                 xal,
    gl_code_combinations         gcc
WHERE
    rct.customer_trx_id         = rctl.customer_trx_id
    AND rct.cust_trx_type_id    = rtt.cust_trx_type_id
    AND rct.org_id              = rtt.org_id
    AND rct.bill_to_customer_id = hca.cust_account_id
    AND hca.party_id            = hp.party_id
    AND xte.source_id_int_1     = rct.customer_trx_id
    AND xte.entity_code         = 'TRANSACTIONS'
    AND xte.application_id      = 222  -- AR
    AND xah.entity_id           = xte.entity_id
    AND xah.application_id      = xte.application_id
    AND xah.accounting_entry_status_code = 'F'  -- Final
    AND xal.ae_header_id        = xah.ae_header_id
    AND xal.application_id      = xah.application_id
    AND xal.code_combination_id = gcc.code_combination_id
    AND xah.period_name         BETWEEN '&period_from' AND '&period_to'
ORDER BY
    rct.trx_number,
    xal.ae_line_num;

SPOOL OFF
