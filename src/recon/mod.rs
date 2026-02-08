pub mod ar_gl;
pub mod ap_gl;
pub mod ce_gl;
pub mod scoring;

use anyhow::Result;
use sqlx::PgPool;

/// Resultado de um match individual.
pub struct MatchResult {
    pub subledger_id: i64,
    pub gl_line_id: Option<i64>,
    pub match_type: String,
    pub score: i32,
    pub status: String, // MATCHED, PARTIAL, UNMATCHED
    pub notes: Option<String>,
}

/// Executa conciliacao para um modulo.
pub async fn run_recon(pool: &PgPool, module: &str) -> Result<ReconSummary> {
    match module {
        "ar" => ar_gl::reconcile(pool).await,
        "ap" => ap_gl::reconcile(pool).await,
        "ce" => ce_gl::reconcile(pool).await,
        "all" => {
            let ar = ar_gl::reconcile(pool).await?;
            let ap = ap_gl::reconcile(pool).await?;
            let ce = ce_gl::reconcile(pool).await?;
            Ok(ReconSummary {
                module: "all".to_string(),
                total: ar.total + ap.total + ce.total,
                matched: ar.matched + ap.matched + ce.matched,
                partial: ar.partial + ap.partial + ce.partial,
                unmatched: ar.unmatched + ap.unmatched + ce.unmatched,
            })
        }
        _ => anyhow::bail!("Modulo invalido: {}", module),
    }
}

pub struct ReconSummary {
    pub module: String,
    pub total: i32,
    pub matched: i32,
    pub partial: i32,
    pub unmatched: i32,
}

/// Insere resultado de match no banco e atualiza flags.
pub async fn save_match(pool: &PgPool, run_id: i64, module: &str, m: &MatchResult) -> Result<()> {
    sqlx::query(
        "INSERT INTO recon_results (run_id, module, subledger_id, gl_line_id, match_type, score, status, notes)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(run_id)
    .bind(module)
    .bind(m.subledger_id)
    .bind(m.gl_line_id)
    .bind(&m.match_type)
    .bind(m.score)
    .bind(&m.status)
    .bind(&m.notes)
    .execute(pool)
    .await?;

    // Marcar subledger entry como matched
    let sl_table = match module {
        "ar" => "stg_ar_entries",
        "ap" => "stg_ap_entries",
        "ce" => "stg_ce_entries",
        _ => return Ok(()),
    };
    if m.status == "MATCHED" || m.status == "PARTIAL" {
        sqlx::query(&format!("UPDATE {} SET matched = TRUE WHERE id = $1", sl_table))
            .bind(m.subledger_id)
            .execute(pool)
            .await?;

        if let Some(gl_id) = m.gl_line_id {
            sqlx::query("UPDATE stg_gl_lines SET matched = TRUE WHERE id = $1")
                .bind(gl_id)
                .execute(pool)
                .await?;
        }
    }

    Ok(())
}

/// Cria registro de run e retorna o ID.
pub async fn create_run(pool: &PgPool, module: &str) -> Result<i64> {
    let row: (i64,) = sqlx::query_as("INSERT INTO recon_runs (module) VALUES ($1) RETURNING id")
        .bind(module)
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

/// Atualiza totais do run.
pub async fn update_run(
    pool: &PgPool,
    run_id: i64,
    total: i32,
    matched: i32,
    partial: i32,
    unmatched: i32,
) -> Result<()> {
    sqlx::query(
        "UPDATE recon_runs SET total_items=$1, matched=$2, partial=$3, unmatched=$4 WHERE id=$5",
    )
    .bind(total)
    .bind(matched)
    .bind(partial)
    .bind(unmatched)
    .bind(run_id)
    .execute(pool)
    .await?;
    Ok(())
}
