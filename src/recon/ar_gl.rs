use super::{create_run, save_match, update_run, MatchResult, ReconSummary};
use super::scoring::{fuzzy_score, text_similarity, values_match};
use anyhow::Result;
use sqlx::PgPool;

#[derive(sqlx::FromRow)]
struct ArEntry {
    id: i64,
    gl_sl_link_id: Option<i64>,
    account: Option<String>,
    gl_date: Option<chrono::NaiveDate>,
    accounted_dr: bigdecimal::BigDecimal,
    accounted_cr: bigdecimal::BigDecimal,
    description: Option<String>,
    trx_number: Option<String>,
}

#[derive(sqlx::FromRow)]
struct GlCandidate {
    id: i64,
    gl_sl_link_id: Option<i64>,
    account: Option<String>,
    accounting_date: Option<chrono::NaiveDate>,
    accounted_dr: bigdecimal::BigDecimal,
    accounted_cr: bigdecimal::BigDecimal,
    description: Option<String>,
    source: Option<String>,
    period: Option<String>,
}

pub async fn reconcile(pool: &PgPool) -> Result<ReconSummary> {
    let run_id = create_run(pool, "ar").await?;

    let entries: Vec<ArEntry> = sqlx::query_as(
        "SELECT id, gl_sl_link_id, account, gl_date, accounted_dr, accounted_cr, description, trx_number
         FROM stg_ar_entries WHERE matched = FALSE ORDER BY id",
    )
    .fetch_all(pool)
    .await?;

    let total = entries.len() as i32;
    let mut matched = 0i32;
    let mut partial = 0i32;
    let mut unmatched = 0i32;

    for entry in &entries {
        let m = try_match(pool, entry).await?;
        match m.status.as_str() {
            "MATCHED" => matched += 1,
            "PARTIAL" => partial += 1,
            _ => unmatched += 1,
        }
        save_match(pool, run_id, "ar", &m).await?;
    }

    update_run(pool, run_id, total, matched, partial, unmatched).await?;

    Ok(ReconSummary {
        module: "ar".to_string(),
        total,
        matched,
        partial,
        unmatched,
    })
}

async fn try_match(pool: &PgPool, entry: &ArEntry) -> Result<MatchResult> {
    let entry_id = entry.id;
    let dr = to_f64(&entry.accounted_dr);
    let cr = to_f64(&entry.accounted_cr);

    // 1. Link direto via gl_sl_link_id
    if let Some(link_id) = entry.gl_sl_link_id {
        let gl: Option<GlCandidate> = sqlx::query_as(
            "SELECT id, gl_sl_link_id, account, accounting_date, accounted_dr, accounted_cr,
                    description, source, period
             FROM stg_gl_lines WHERE gl_sl_link_id = $1 AND matched = FALSE LIMIT 1",
        )
        .bind(link_id)
        .fetch_optional(pool)
        .await?;

        if let Some(g) = gl {
            return Ok(MatchResult {
                subledger_id: entry_id,
                gl_line_id: Some(g.id),
                match_type: "link_direto".to_string(),
                score: 100,
                status: "MATCHED".to_string(),
                notes: Some(format!("gl_sl_link_id={}", link_id)),
            });
        }
    }

    // 2. Valor exato + Conta + Data
    if let (Some(account), Some(gl_date)) = (&entry.account, entry.gl_date) {
        let candidates: Vec<GlCandidate> = sqlx::query_as(
            "SELECT id, gl_sl_link_id, account, accounting_date, accounted_dr, accounted_cr,
                    description, source, period
             FROM stg_gl_lines
             WHERE account = $1 AND accounting_date = $2 AND matched = FALSE",
        )
        .bind(account)
        .bind(gl_date)
        .fetch_all(pool)
        .await?;

        for c in &candidates {
            if values_match(dr, cr, to_f64(&c.accounted_dr), to_f64(&c.accounted_cr)) {
                return Ok(MatchResult {
                    subledger_id: entry_id,
                    gl_line_id: Some(c.id),
                    match_type: "valor_conta_data".to_string(),
                    score: 95,
                    status: "MATCHED".to_string(),
                    notes: None,
                });
            }
        }
    }

    // 3. Valor exato + Conta + Periodo
    if let Some(account) = &entry.account {
        let candidates: Vec<GlCandidate> = sqlx::query_as(
            "SELECT id, gl_sl_link_id, account, accounting_date, accounted_dr, accounted_cr,
                    description, source, period
             FROM stg_gl_lines
             WHERE account = $1 AND matched = FALSE",
        )
        .bind(account)
        .fetch_all(pool)
        .await?;

        for c in &candidates {
            if values_match(dr, cr, to_f64(&c.accounted_dr), to_f64(&c.accounted_cr)) {
                // Mesmo periodo (mesmo mes)
                if let (Some(gl_date), Some(c_date)) = (entry.gl_date, c.accounting_date) {
                    if gl_date.format("%Y-%m").to_string() == c_date.format("%Y-%m").to_string() {
                        return Ok(MatchResult {
                            subledger_id: entry_id,
                            gl_line_id: Some(c.id),
                            match_type: "valor_conta_periodo".to_string(),
                            score: 85,
                            status: "MATCHED".to_string(),
                            notes: None,
                        });
                    }
                }
            }
        }
    }

    // 4. Valor exato + Source/Category (Receivables)
    let candidates: Vec<GlCandidate> = sqlx::query_as(
        "SELECT id, gl_sl_link_id, account, accounting_date, accounted_dr, accounted_cr,
                description, source, period
         FROM stg_gl_lines
         WHERE source = 'Receivables' AND matched = FALSE",
    )
    .fetch_all(pool)
    .await?;

    for c in &candidates {
        if values_match(dr, cr, to_f64(&c.accounted_dr), to_f64(&c.accounted_cr)) {
            return Ok(MatchResult {
                subledger_id: entry_id,
                gl_line_id: Some(c.id),
                match_type: "valor_tipo".to_string(),
                score: 75,
                status: "MATCHED".to_string(),
                notes: Some("source=Receivables".to_string()),
            });
        }
    }

    // 5. Fuzzy match na descricao
    if let Some(entry_desc) = &entry.description {
        let all_unmatched: Vec<GlCandidate> = sqlx::query_as(
            "SELECT id, gl_sl_link_id, account, accounting_date, accounted_dr, accounted_cr,
                    description, source, period
             FROM stg_gl_lines
             WHERE matched = FALSE AND source = 'Receivables'
             LIMIT 500",
        )
        .fetch_all(pool)
        .await?;

        let mut best: Option<(i64, f64)> = None;
        for c in &all_unmatched {
            if let Some(gl_desc) = &c.description {
                let sim = text_similarity(entry_desc, gl_desc);
                // Bonus se o trx_number aparece na descricao do GL
                let bonus = if let Some(trx) = &entry.trx_number {
                    if gl_desc.contains(trx.as_str()) { 0.15 } else { 0.0 }
                } else {
                    0.0
                };
                let total_sim = (sim + bonus).min(1.0);
                if total_sim >= 0.65 {
                    if best.is_none() || total_sim > best.unwrap().1 {
                        best = Some((c.id, total_sim));
                    }
                }
            }
        }

        if let Some((gl_id, sim)) = best {
            let score = fuzzy_score(sim);
            if score > 0 {
                return Ok(MatchResult {
                    subledger_id: entry_id,
                    gl_line_id: Some(gl_id),
                    match_type: "fuzzy".to_string(),
                    score,
                    status: "PARTIAL".to_string(),
                    notes: Some(format!("similaridade={:.0}%", sim * 100.0)),
                });
            }
        }
    }

    // 6. Agrupamento por valor - soma de GL lines = subledger amount
    if let Some(account) = &entry.account {
        let gl_lines: Vec<GlCandidate> = sqlx::query_as(
            "SELECT id, gl_sl_link_id, account, accounting_date, accounted_dr, accounted_cr,
                    description, source, period
             FROM stg_gl_lines
             WHERE account = $1 AND matched = FALSE AND source = 'Receivables'
             ORDER BY id",
        )
        .bind(account)
        .fetch_all(pool)
        .await?;

        // Tenta encontrar combinacao de 2-3 GL lines que somam ao valor do AR entry
        if let Some(gl_id) = find_grouped_match(dr, cr, &gl_lines) {
            return Ok(MatchResult {
                subledger_id: entry_id,
                gl_line_id: Some(gl_id),
                match_type: "agrupamento".to_string(),
                score: 60,
                status: "PARTIAL".to_string(),
                notes: Some("match por agrupamento de valores".to_string()),
            });
        }
    }

    // Nenhum match
    Ok(MatchResult {
        subledger_id: entry_id,
        gl_line_id: None,
        match_type: "nenhum".to_string(),
        score: 0,
        status: "UNMATCHED".to_string(),
        notes: None,
    })
}

fn find_grouped_match(target_dr: f64, target_cr: f64, candidates: &[GlCandidate]) -> Option<i64> {
    let tolerance = 0.01;
    // Tenta encontrar par de GL lines cuja soma bate
    for (i, a) in candidates.iter().enumerate() {
        for b in candidates.iter().skip(i + 1) {
            let sum_dr = to_f64(&a.accounted_dr) + to_f64(&b.accounted_dr);
            let sum_cr = to_f64(&a.accounted_cr) + to_f64(&b.accounted_cr);
            if (sum_dr - target_dr).abs() < tolerance && (sum_cr - target_cr).abs() < tolerance {
                return Some(a.id); // retorna o primeiro do grupo
            }
        }
    }
    None
}

fn to_f64(bd: &bigdecimal::BigDecimal) -> f64 {
    use bigdecimal::ToPrimitive;
    bd.to_f64().unwrap_or(0.0)
}
