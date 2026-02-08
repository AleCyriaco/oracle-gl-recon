use super::{create_run, save_match, update_run, MatchResult, ReconSummary};
use super::scoring::{fuzzy_score, text_similarity, values_match};
use anyhow::Result;
use sqlx::PgPool;

#[derive(sqlx::FromRow)]
struct CeEntry {
    id: i64,
    gl_sl_link_id: Option<i64>,
    account: Option<String>,
    gl_date: Option<chrono::NaiveDate>,
    accounted_dr: bigdecimal::BigDecimal,
    accounted_cr: bigdecimal::BigDecimal,
    description: Option<String>,
    reference: Option<String>,
}

#[derive(sqlx::FromRow)]
struct GlCandidate {
    id: i64,
    account: Option<String>,
    accounting_date: Option<chrono::NaiveDate>,
    accounted_dr: bigdecimal::BigDecimal,
    accounted_cr: bigdecimal::BigDecimal,
    description: Option<String>,
    source: Option<String>,
}

pub async fn reconcile(pool: &PgPool) -> Result<ReconSummary> {
    let run_id = create_run(pool, "ce").await?;

    let entries: Vec<CeEntry> = sqlx::query_as(
        "SELECT id, gl_sl_link_id, account, gl_date, accounted_dr, accounted_cr, description, reference
         FROM stg_ce_entries WHERE matched = FALSE ORDER BY id",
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
        save_match(pool, run_id, "ce", &m).await?;
    }

    update_run(pool, run_id, total, matched, partial, unmatched).await?;

    Ok(ReconSummary {
        module: "ce".to_string(),
        total,
        matched,
        partial,
        unmatched,
    })
}

async fn try_match(pool: &PgPool, entry: &CeEntry) -> Result<MatchResult> {
    let entry_id = entry.id;
    let dr = to_f64(&entry.accounted_dr);
    let cr = to_f64(&entry.accounted_cr);

    // 1. Link direto
    if let Some(link_id) = entry.gl_sl_link_id {
        let gl: Option<GlCandidate> = sqlx::query_as(
            "SELECT id, account, accounting_date, accounted_dr, accounted_cr, description, source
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
            "SELECT id, account, accounting_date, accounted_dr, accounted_cr, description, source
             FROM stg_gl_lines WHERE account = $1 AND accounting_date = $2 AND matched = FALSE",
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
            "SELECT id, account, accounting_date, accounted_dr, accounted_cr, description, source
             FROM stg_gl_lines WHERE account = $1 AND matched = FALSE",
        )
        .bind(account)
        .fetch_all(pool)
        .await?;

        for c in &candidates {
            if values_match(dr, cr, to_f64(&c.accounted_dr), to_f64(&c.accounted_cr)) {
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

    // 4. Valor + Source (Cash Management)
    let candidates: Vec<GlCandidate> = sqlx::query_as(
        "SELECT id, account, accounting_date, accounted_dr, accounted_cr, description, source
         FROM stg_gl_lines WHERE source = 'Cash Management' AND matched = FALSE",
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
                notes: Some("source=Cash Management".to_string()),
            });
        }
    }

    // 5. Fuzzy match
    if let Some(entry_desc) = &entry.description {
        let all_unmatched: Vec<GlCandidate> = sqlx::query_as(
            "SELECT id, account, accounting_date, accounted_dr, accounted_cr, description, source
             FROM stg_gl_lines WHERE matched = FALSE AND source = 'Cash Management' LIMIT 500",
        )
        .fetch_all(pool)
        .await?;

        let mut best: Option<(i64, f64)> = None;
        for c in &all_unmatched {
            if let Some(gl_desc) = &c.description {
                let sim = text_similarity(entry_desc, gl_desc);
                // Bonus se a referencia aparece na descricao
                let bonus = if let Some(ref_text) = &entry.reference {
                    if gl_desc.contains(ref_text.as_str()) { 0.15 } else { 0.0 }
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

    // 6. Agrupamento
    if let Some(account) = &entry.account {
        let gl_lines: Vec<GlCandidate> = sqlx::query_as(
            "SELECT id, account, accounting_date, accounted_dr, accounted_cr, description, source
             FROM stg_gl_lines WHERE account = $1 AND matched = FALSE ORDER BY id",
        )
        .bind(account)
        .fetch_all(pool)
        .await?;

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
    for (i, a) in candidates.iter().enumerate() {
        for b in candidates.iter().skip(i + 1) {
            let sum_dr = to_f64(&a.accounted_dr) + to_f64(&b.accounted_dr);
            let sum_cr = to_f64(&a.accounted_cr) + to_f64(&b.accounted_cr);
            if (sum_dr - target_dr).abs() < tolerance && (sum_cr - target_cr).abs() < tolerance {
                return Some(a.id);
            }
        }
    }
    None
}

fn to_f64(bd: &bigdecimal::BigDecimal) -> f64 {
    use bigdecimal::ToPrimitive;
    bd.to_f64().unwrap_or(0.0)
}
