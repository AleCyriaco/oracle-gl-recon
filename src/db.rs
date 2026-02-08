use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

pub async fn connect() -> anyhow::Result<PgPool> {
    let url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://recon:recon123@localhost:5432/gl_recon".to_string());

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await?;

    Ok(pool)
}

/// Limpa tabela de staging antes de nova importacao.
pub async fn truncate_staging(pool: &PgPool, module: &str) -> anyhow::Result<()> {
    let table = match module {
        "gl" => "stg_gl_lines",
        "ar" => "stg_ar_entries",
        "ap" => "stg_ap_entries",
        "ce" => "stg_ce_entries",
        _ => anyhow::bail!("Modulo invalido: {}", module),
    };
    sqlx::query(&format!("TRUNCATE TABLE {} RESTART IDENTITY", table))
        .execute(pool)
        .await?;
    Ok(())
}

/// Reseta flags de matched para re-conciliacao.
pub async fn reset_matched(pool: &PgPool, module: &str) -> anyhow::Result<()> {
    let tables = match module {
        "ar" => vec!["stg_ar_entries", "stg_gl_lines"],
        "ap" => vec!["stg_ap_entries", "stg_gl_lines"],
        "ce" => vec!["stg_ce_entries", "stg_gl_lines"],
        "all" => vec![
            "stg_ar_entries",
            "stg_ap_entries",
            "stg_ce_entries",
            "stg_gl_lines",
        ],
        _ => anyhow::bail!("Modulo invalido: {}", module),
    };
    for table in tables {
        sqlx::query(&format!("UPDATE {} SET matched = FALSE", table))
            .execute(pool)
            .await?;
    }
    Ok(())
}
