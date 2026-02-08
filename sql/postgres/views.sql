-- Views de relatorio

-- Resumo por modulo
CREATE OR REPLACE VIEW v_recon_summary AS
SELECT
    r.module,
    r.id AS run_id,
    r.run_date,
    r.total_items,
    r.matched,
    r.partial,
    r.unmatched,
    CASE WHEN r.total_items > 0
        THEN ROUND(r.matched * 100.0 / r.total_items, 1)
        ELSE 0
    END AS pct_matched
FROM recon_runs r
WHERE r.run_date = (
    SELECT MAX(r2.run_date) FROM recon_runs r2 WHERE r2.module = r.module
);

-- Itens nao conciliados do AR
CREATE OR REPLACE VIEW v_ar_unmatched AS
SELECT
    a.id, a.trx_number, a.trx_type, a.trx_date, a.customer_name,
    a.amount, a.currency, a.gl_date, a.account,
    a.entered_dr, a.entered_cr, a.description
FROM stg_ar_entries a
WHERE a.matched = FALSE;

-- Itens nao conciliados do AP
CREATE OR REPLACE VIEW v_ap_unmatched AS
SELECT
    a.id, a.invoice_num, a.invoice_type, a.invoice_date, a.vendor_name,
    a.amount, a.currency, a.gl_date, a.account,
    a.entered_dr, a.entered_cr, a.description
FROM stg_ap_entries a
WHERE a.matched = FALSE;

-- Itens nao conciliados do CE
CREATE OR REPLACE VIEW v_ce_unmatched AS
SELECT
    c.id, c.statement_number, c.statement_date, c.bank_account,
    c.line_number, c.trx_type, c.amount, c.currency,
    c.trx_date, c.gl_date, c.description
FROM stg_ce_entries c
WHERE c.matched = FALSE;

-- Detalhes de conciliacao com dados do GL
CREATE OR REPLACE VIEW v_recon_detail AS
SELECT
    rr.id,
    rr.module,
    rr.subledger_id,
    rr.gl_line_id,
    rr.match_type,
    rr.score,
    rr.status,
    rr.notes,
    g.journal_name,
    g.accounting_date AS gl_date,
    g.account AS gl_account,
    g.accounted_dr AS gl_dr,
    g.accounted_cr AS gl_cr,
    g.description AS gl_description,
    g.source AS gl_source
FROM recon_results rr
LEFT JOIN stg_gl_lines g ON g.id = rr.gl_line_id;
