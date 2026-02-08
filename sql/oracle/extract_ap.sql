-- =============================================
-- Extracao AP - Accounts Payable (Oracle R12)
-- Usa XLA (Subledger Accounting) para rastrear
-- lancamentos contabeis do AP ate o GL.
-- Ajuste o periodo antes de executar.
-- =============================================

SET COLSEP ','
SET PAGESIZE 0
SET TRIMSPOOL ON
SET LINESIZE 2000
SET FEEDBACK OFF
SET HEADING ON
SET WRAP OFF

SPOOL ap_entries.csv

SELECT
    ai.invoice_num                                       AS invoice_num,
    DECODE(ai.invoice_type_lookup_code,
        'STANDARD', 'Standard',
        'CREDIT', 'Credit Memo',
        'DEBIT', 'Debit Memo',
        'PREPAYMENT', 'Prepayment',
        ai.invoice_type_lookup_code)                     AS invoice_type,
    TO_CHAR(ai.invoice_date, 'YYYY-MM-DD')               AS invoice_date,
    pv.vendor_name                                        AS vendor_name,
    NVL(ai.invoice_amount, 0)                             AS amount,
    ai.invoice_currency_code                              AS currency,
    TO_CHAR(xah.accounting_date, 'YYYY-MM-DD')            AS gl_date,
    gcc.segment1 || '.' || gcc.segment2 || '.' ||
    gcc.segment3 || '.' || gcc.segment4 || '.' ||
    gcc.segment5 || '.' || gcc.segment6                   AS account,
    NVL(xal.entered_dr, 0)                                AS entered_dr,
    NVL(xal.entered_cr, 0)                                AS entered_cr,
    NVL(xal.accounted_dr, 0)                              AS accounted_dr,
    NVL(xal.accounted_cr, 0)                              AS accounted_cr,
    REPLACE(REPLACE(xal.description, CHR(10), ' '), ',', ';') AS description,
    xah.ae_header_id                                      AS xla_ae_header_id,
    xal.gl_sl_link_id                                     AS gl_sl_link_id
FROM
    ap_invoices_all              ai,
    ap_suppliers                 pv,
    xla_transaction_entities     xte,
    xla_ae_headers               xah,
    xla_ae_lines                 xal,
    gl_code_combinations         gcc
WHERE
    ai.vendor_id                = pv.vendor_id
    AND xte.source_id_int_1     = ai.invoice_id
    AND xte.entity_code         = 'AP_INVOICES'
    AND xte.application_id      = 200  -- AP
    AND xah.entity_id           = xte.entity_id
    AND xah.application_id      = xte.application_id
    AND xah.accounting_entry_status_code = 'F'
    AND xal.ae_header_id        = xah.ae_header_id
    AND xal.application_id      = xah.application_id
    AND xal.code_combination_id = gcc.code_combination_id
    AND xah.period_name         BETWEEN '&period_from' AND '&period_to'
ORDER BY
    ai.invoice_num,
    xal.ae_line_num;

SPOOL OFF
