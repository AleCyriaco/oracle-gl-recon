use anyhow::Result;
use sqlx::PgPool;
use std::path::Path;

pub async fn import_csv(pool: &PgPool, module: &str, file_path: &Path) -> Result<u64> {
    match module {
        "gl" => import_gl(pool, file_path).await,
        "ar" => import_ar(pool, file_path).await,
        "ap" => import_ap(pool, file_path).await,
        "ce" => import_ce(pool, file_path).await,
        _ => anyhow::bail!("Modulo invalido: {}", module),
    }
}

async fn import_gl(pool: &PgPool, file_path: &Path) -> Result<u64> {
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_path(file_path)?;

    let mut count: u64 = 0;
    for result in rdr.records() {
        let rec = result?;
        sqlx::query(
            "INSERT INTO stg_gl_lines
             (je_header_id, je_line_num, batch_name, journal_name, period,
              accounting_date, account, entered_dr, entered_cr, accounted_dr, accounted_cr,
              currency, description, source, category, gl_sl_link_id, reference)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17)",
        )
        .bind(parse_i64(&rec, 0))
        .bind(parse_i32(&rec, 1))
        .bind(get_str(&rec, 2))
        .bind(get_str(&rec, 3))
        .bind(get_str(&rec, 4))
        .bind(parse_date(&rec, 5))
        .bind(get_str(&rec, 6))
        .bind(parse_decimal(&rec, 7))
        .bind(parse_decimal(&rec, 8))
        .bind(parse_decimal(&rec, 9))
        .bind(parse_decimal(&rec, 10))
        .bind(get_str(&rec, 11))
        .bind(get_str(&rec, 12))
        .bind(get_str(&rec, 13))
        .bind(get_str(&rec, 14))
        .bind(parse_i64(&rec, 15))
        .bind(get_str(&rec, 16))
        .execute(pool)
        .await?;
        count += 1;
    }
    Ok(count)
}

async fn import_ar(pool: &PgPool, file_path: &Path) -> Result<u64> {
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_path(file_path)?;

    let mut count: u64 = 0;
    for result in rdr.records() {
        let rec = result?;
        sqlx::query(
            "INSERT INTO stg_ar_entries
             (trx_number, trx_type, trx_date, customer_name, amount, currency,
              gl_date, account, entered_dr, entered_cr, accounted_dr, accounted_cr,
              description, xla_ae_header_id, gl_sl_link_id)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)",
        )
        .bind(get_str(&rec, 0))
        .bind(get_str(&rec, 1))
        .bind(parse_date(&rec, 2))
        .bind(get_str(&rec, 3))
        .bind(parse_decimal(&rec, 4))
        .bind(get_str(&rec, 5))
        .bind(parse_date(&rec, 6))
        .bind(get_str(&rec, 7))
        .bind(parse_decimal(&rec, 8))
        .bind(parse_decimal(&rec, 9))
        .bind(parse_decimal(&rec, 10))
        .bind(parse_decimal(&rec, 11))
        .bind(get_str(&rec, 12))
        .bind(parse_i64(&rec, 13))
        .bind(parse_i64(&rec, 14))
        .execute(pool)
        .await?;
        count += 1;
    }
    Ok(count)
}

async fn import_ap(pool: &PgPool, file_path: &Path) -> Result<u64> {
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_path(file_path)?;

    let mut count: u64 = 0;
    for result in rdr.records() {
        let rec = result?;
        sqlx::query(
            "INSERT INTO stg_ap_entries
             (invoice_num, invoice_type, invoice_date, vendor_name, amount, currency,
              gl_date, account, entered_dr, entered_cr, accounted_dr, accounted_cr,
              description, xla_ae_header_id, gl_sl_link_id)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)",
        )
        .bind(get_str(&rec, 0))
        .bind(get_str(&rec, 1))
        .bind(parse_date(&rec, 2))
        .bind(get_str(&rec, 3))
        .bind(parse_decimal(&rec, 4))
        .bind(get_str(&rec, 5))
        .bind(parse_date(&rec, 6))
        .bind(get_str(&rec, 7))
        .bind(parse_decimal(&rec, 8))
        .bind(parse_decimal(&rec, 9))
        .bind(parse_decimal(&rec, 10))
        .bind(parse_decimal(&rec, 11))
        .bind(get_str(&rec, 12))
        .bind(parse_i64(&rec, 13))
        .bind(parse_i64(&rec, 14))
        .execute(pool)
        .await?;
        count += 1;
    }
    Ok(count)
}

async fn import_ce(pool: &PgPool, file_path: &Path) -> Result<u64> {
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_path(file_path)?;

    let mut count: u64 = 0;
    for result in rdr.records() {
        let rec = result?;
        sqlx::query(
            "INSERT INTO stg_ce_entries
             (statement_number, statement_date, bank_account, line_number, trx_type,
              amount, currency, status, trx_date, gl_date, account,
              entered_dr, entered_cr, accounted_dr, accounted_cr,
              description, reference, gl_sl_link_id)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18)",
        )
        .bind(get_str(&rec, 0))
        .bind(parse_date(&rec, 1))
        .bind(get_str(&rec, 2))
        .bind(parse_i32(&rec, 3))
        .bind(get_str(&rec, 4))
        .bind(parse_decimal(&rec, 5))
        .bind(get_str(&rec, 6))
        .bind(get_str(&rec, 7))
        .bind(parse_date(&rec, 8))
        .bind(parse_date(&rec, 9))
        .bind(get_str(&rec, 10))
        .bind(parse_decimal(&rec, 11))
        .bind(parse_decimal(&rec, 12))
        .bind(parse_decimal(&rec, 13))
        .bind(parse_decimal(&rec, 14))
        .bind(get_str(&rec, 15))
        .bind(get_str(&rec, 16))
        .bind(parse_i64(&rec, 17))
        .execute(pool)
        .await?;
        count += 1;
    }
    Ok(count)
}

// -- helpers --

fn get_str(rec: &csv::StringRecord, idx: usize) -> Option<String> {
    rec.get(idx)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn parse_i64(rec: &csv::StringRecord, idx: usize) -> Option<i64> {
    rec.get(idx)
        .and_then(|s| s.trim().parse::<i64>().ok())
}

fn parse_i32(rec: &csv::StringRecord, idx: usize) -> Option<i32> {
    rec.get(idx)
        .and_then(|s| s.trim().parse::<i32>().ok())
}

fn parse_decimal(rec: &csv::StringRecord, idx: usize) -> bigdecimal::BigDecimal {
    use std::str::FromStr;
    rec.get(idx)
        .and_then(|s| bigdecimal::BigDecimal::from_str(s.trim()).ok())
        .unwrap_or_else(|| bigdecimal::BigDecimal::from(0))
}

fn parse_date(rec: &csv::StringRecord, idx: usize) -> Option<chrono::NaiveDate> {
    rec.get(idx)
        .and_then(|s| chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok())
}
