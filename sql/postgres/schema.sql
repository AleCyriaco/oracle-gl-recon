-- =============================================
-- Schema: Conciliacao Contabil Oracle R12 → GL
-- =============================================

-- Staging: Lancamentos do GL
CREATE TABLE IF NOT EXISTS stg_gl_lines (
    id              BIGSERIAL PRIMARY KEY,
    je_header_id    BIGINT,
    je_line_num     INT,
    batch_name      TEXT,
    journal_name    TEXT,
    period          VARCHAR(15),
    accounting_date DATE,
    account         VARCHAR(250),
    entered_dr      NUMERIC(20,2) DEFAULT 0,
    entered_cr      NUMERIC(20,2) DEFAULT 0,
    accounted_dr    NUMERIC(20,2) DEFAULT 0,
    accounted_cr    NUMERIC(20,2) DEFAULT 0,
    currency        VARCHAR(15),
    description     TEXT,
    source          VARCHAR(50),
    category        VARCHAR(50),
    gl_sl_link_id   BIGINT,
    reference       TEXT,
    matched         BOOLEAN DEFAULT FALSE
);

-- Staging: Lancamentos do AR
CREATE TABLE IF NOT EXISTS stg_ar_entries (
    id                  BIGSERIAL PRIMARY KEY,
    trx_number          VARCHAR(50),
    trx_type            VARCHAR(50),
    trx_date            DATE,
    customer_name       TEXT,
    amount              NUMERIC(20,2),
    currency            VARCHAR(15),
    gl_date             DATE,
    account             VARCHAR(250),
    entered_dr          NUMERIC(20,2) DEFAULT 0,
    entered_cr          NUMERIC(20,2) DEFAULT 0,
    accounted_dr        NUMERIC(20,2) DEFAULT 0,
    accounted_cr        NUMERIC(20,2) DEFAULT 0,
    description         TEXT,
    xla_ae_header_id    BIGINT,
    gl_sl_link_id       BIGINT,
    matched             BOOLEAN DEFAULT FALSE
);

-- Staging: Lancamentos do AP
CREATE TABLE IF NOT EXISTS stg_ap_entries (
    id                  BIGSERIAL PRIMARY KEY,
    invoice_num         VARCHAR(50),
    invoice_type        VARCHAR(50),
    invoice_date        DATE,
    vendor_name         TEXT,
    amount              NUMERIC(20,2),
    currency            VARCHAR(15),
    gl_date             DATE,
    account             VARCHAR(250),
    entered_dr          NUMERIC(20,2) DEFAULT 0,
    entered_cr          NUMERIC(20,2) DEFAULT 0,
    accounted_dr        NUMERIC(20,2) DEFAULT 0,
    accounted_cr        NUMERIC(20,2) DEFAULT 0,
    description         TEXT,
    xla_ae_header_id    BIGINT,
    gl_sl_link_id       BIGINT,
    matched             BOOLEAN DEFAULT FALSE
);

-- Staging: Lancamentos do CE (Cash Management)
CREATE TABLE IF NOT EXISTS stg_ce_entries (
    id                  BIGSERIAL PRIMARY KEY,
    statement_number    VARCHAR(50),
    statement_date      DATE,
    bank_account        VARCHAR(100),
    line_number         INT,
    trx_type            VARCHAR(50),
    amount              NUMERIC(20,2),
    currency            VARCHAR(15),
    status              VARCHAR(30),
    trx_date            DATE,
    gl_date             DATE,
    account             VARCHAR(250),
    entered_dr          NUMERIC(20,2) DEFAULT 0,
    entered_cr          NUMERIC(20,2) DEFAULT 0,
    accounted_dr        NUMERIC(20,2) DEFAULT 0,
    accounted_cr        NUMERIC(20,2) DEFAULT 0,
    description         TEXT,
    reference           TEXT,
    gl_sl_link_id       BIGINT,
    matched             BOOLEAN DEFAULT FALSE
);

-- Resultados da conciliacao
CREATE TABLE IF NOT EXISTS recon_results (
    id              BIGSERIAL PRIMARY KEY,
    run_id          BIGINT NOT NULL,
    module          VARCHAR(5) NOT NULL,  -- AR, AP, CE
    subledger_id    BIGINT NOT NULL,
    gl_line_id      BIGINT,
    match_type      VARCHAR(30),          -- link_direto, valor_conta_data, valor_conta_periodo, valor_tipo, fuzzy, agrupamento
    score           INT DEFAULT 0,        -- 0-100
    status          VARCHAR(15) NOT NULL, -- MATCHED, PARTIAL, UNMATCHED
    notes           TEXT,
    created_at      TIMESTAMP DEFAULT NOW()
);

-- Historico de execucoes
CREATE TABLE IF NOT EXISTS recon_runs (
    id              BIGSERIAL PRIMARY KEY,
    module          VARCHAR(5) NOT NULL,
    run_date        TIMESTAMP DEFAULT NOW(),
    total_items     INT DEFAULT 0,
    matched         INT DEFAULT 0,
    partial         INT DEFAULT 0,
    unmatched       INT DEFAULT 0
);

-- Indices para performance
CREATE INDEX IF NOT EXISTS idx_gl_sl_link ON stg_gl_lines (gl_sl_link_id) WHERE gl_sl_link_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_gl_account_date ON stg_gl_lines (account, accounting_date);
CREATE INDEX IF NOT EXISTS idx_gl_source ON stg_gl_lines (source, category);
CREATE INDEX IF NOT EXISTS idx_gl_matched ON stg_gl_lines (matched);
CREATE INDEX IF NOT EXISTS idx_gl_amounts ON stg_gl_lines (accounted_dr, accounted_cr);

CREATE INDEX IF NOT EXISTS idx_ar_sl_link ON stg_ar_entries (gl_sl_link_id) WHERE gl_sl_link_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_ar_matched ON stg_ar_entries (matched);

CREATE INDEX IF NOT EXISTS idx_ap_sl_link ON stg_ap_entries (gl_sl_link_id) WHERE gl_sl_link_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_ap_matched ON stg_ap_entries (matched);

CREATE INDEX IF NOT EXISTS idx_ce_sl_link ON stg_ce_entries (gl_sl_link_id) WHERE gl_sl_link_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_ce_matched ON stg_ce_entries (matched);

CREATE INDEX IF NOT EXISTS idx_recon_results_run ON recon_results (run_id, module);
CREATE INDEX IF NOT EXISTS idx_recon_results_status ON recon_results (module, status);
