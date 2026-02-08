use askama::Template;
use axum::{
    extract::{Path, Query, State},
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

pub fn build_routes(pool: PgPool) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/recon/{module}", get(recon_list))
        .route("/recon/{module}/{id}", get(recon_detail))
        .route("/api/summary", get(api_summary))
        .route("/api/recon/{module}", get(api_recon))
        .route("/api/run/{module}", post(api_run))
        .with_state(pool)
}

// -- Templates --

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    modules: Vec<ModuleSummary>,
}

#[derive(Template)]
#[template(path = "recon.html")]
struct ReconTemplate {
    module: String,
    items: Vec<ReconItem>,
}

#[derive(Template)]
#[template(path = "detail.html")]
struct DetailTemplate {
    item: ReconDetailItem,
}

// -- Data structs --

#[derive(Serialize, sqlx::FromRow, Clone)]
struct ModuleSummary {
    module: String,
    run_id: Option<i64>,
    total_items: Option<i32>,
    matched: Option<i32>,
    partial: Option<i32>,
    unmatched: Option<i32>,
    pct_matched: Option<bigdecimal::BigDecimal>,
}

#[derive(Serialize, sqlx::FromRow)]
struct ReconItem {
    id: i64,
    module: String,
    subledger_id: i64,
    gl_line_id: Option<i64>,
    match_type: Option<String>,
    score: Option<i32>,
    status: String,
    notes: Option<String>,
}

#[derive(Serialize, sqlx::FromRow)]
struct ReconDetailItem {
    id: i64,
    module: String,
    subledger_id: i64,
    gl_line_id: Option<i64>,
    match_type: Option<String>,
    score: Option<i32>,
    status: String,
    notes: Option<String>,
    journal_name: Option<String>,
    gl_date: Option<chrono::NaiveDate>,
    gl_account: Option<String>,
    gl_dr: Option<bigdecimal::BigDecimal>,
    gl_cr: Option<bigdecimal::BigDecimal>,
    gl_description: Option<String>,
    gl_source: Option<String>,
}

#[derive(Deserialize)]
struct ReconQuery {
    status: Option<String>,
}

fn render_html<T: Template>(tmpl: T) -> Html<String> {
    Html(tmpl.render().unwrap_or_else(|e| format!("Erro no template: {}", e)))
}

// -- Handlers --

async fn index(State(pool): State<PgPool>) -> impl IntoResponse {
    let modules: Vec<ModuleSummary> = sqlx::query_as(
        "SELECT module, run_id, total_items, matched, partial, unmatched, pct_matched
         FROM v_recon_summary ORDER BY module",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    render_html(IndexTemplate { modules })
}

async fn recon_list(
    State(pool): State<PgPool>,
    Path(module): Path<String>,
    Query(q): Query<ReconQuery>,
) -> impl IntoResponse {
    let items: Vec<ReconItem> = if let Some(status) = &q.status {
        sqlx::query_as(
            "SELECT rr.id, rr.module, rr.subledger_id, rr.gl_line_id, rr.match_type, rr.score, rr.status, rr.notes
             FROM recon_results rr
             JOIN recon_runs ru ON ru.id = rr.run_id
             WHERE rr.module = $1 AND rr.status = $2
             AND ru.run_date = (SELECT MAX(run_date) FROM recon_runs WHERE module = $1)
             ORDER BY rr.id LIMIT 500",
        )
        .bind(&module)
        .bind(status)
        .fetch_all(&pool)
        .await
        .unwrap_or_default()
    } else {
        sqlx::query_as(
            "SELECT rr.id, rr.module, rr.subledger_id, rr.gl_line_id, rr.match_type, rr.score, rr.status, rr.notes
             FROM recon_results rr
             JOIN recon_runs ru ON ru.id = rr.run_id
             WHERE rr.module = $1
             AND ru.run_date = (SELECT MAX(run_date) FROM recon_runs WHERE module = $1)
             ORDER BY rr.id LIMIT 500",
        )
        .bind(&module)
        .fetch_all(&pool)
        .await
        .unwrap_or_default()
    };

    render_html(ReconTemplate { module, items })
}

async fn recon_detail(
    State(pool): State<PgPool>,
    Path((module, id)): Path<(String, i64)>,
) -> impl IntoResponse {
    let item: Option<ReconDetailItem> = sqlx::query_as(
        "SELECT id, module, subledger_id, gl_line_id, match_type, score, status, notes,
                journal_name, gl_date, gl_account, gl_dr, gl_cr, gl_description, gl_source
         FROM v_recon_detail WHERE id = $1 AND module = $2",
    )
    .bind(id)
    .bind(&module)
    .fetch_optional(&pool)
    .await
    .unwrap_or(None);

    match item {
        Some(item) => render_html(DetailTemplate { item }),
        None => Html("<h1>Item nao encontrado</h1>".to_string()),
    }
}

async fn api_summary(State(pool): State<PgPool>) -> impl IntoResponse {
    let modules: Vec<ModuleSummary> = sqlx::query_as(
        "SELECT module, run_id, total_items, matched, partial, unmatched, pct_matched
         FROM v_recon_summary ORDER BY module",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    Json(modules)
}

async fn api_recon(
    State(pool): State<PgPool>,
    Path(module): Path<String>,
    Query(q): Query<ReconQuery>,
) -> impl IntoResponse {
    let items: Vec<ReconItem> = if let Some(status) = &q.status {
        sqlx::query_as(
            "SELECT rr.id, rr.module, rr.subledger_id, rr.gl_line_id, rr.match_type, rr.score, rr.status, rr.notes
             FROM recon_results rr
             JOIN recon_runs ru ON ru.id = rr.run_id
             WHERE rr.module = $1 AND rr.status = $2
             AND ru.run_date = (SELECT MAX(run_date) FROM recon_runs WHERE module = $1)
             ORDER BY rr.id",
        )
        .bind(&module)
        .bind(status)
        .fetch_all(&pool)
        .await
        .unwrap_or_default()
    } else {
        sqlx::query_as(
            "SELECT rr.id, rr.module, rr.subledger_id, rr.gl_line_id, rr.match_type, rr.score, rr.status, rr.notes
             FROM recon_results rr
             JOIN recon_runs ru ON ru.id = rr.run_id
             WHERE rr.module = $1
             AND ru.run_date = (SELECT MAX(run_date) FROM recon_runs WHERE module = $1)
             ORDER BY rr.id",
        )
        .bind(&module)
        .fetch_all(&pool)
        .await
        .unwrap_or_default()
    };

    Json(items)
}

#[derive(Serialize)]
struct RunResponse {
    module: String,
    total: i32,
    matched: i32,
    partial: i32,
    unmatched: i32,
}

async fn api_run(State(pool): State<PgPool>, Path(module): Path<String>) -> impl IntoResponse {
    match crate::recon::run_recon(&pool, &module).await {
        Ok(summary) => Json(RunResponse {
            module: summary.module,
            total: summary.total,
            matched: summary.matched,
            partial: summary.partial,
            unmatched: summary.unmatched,
        })
        .into_response(),
        Err(e) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            format!("Erro: {}", e),
        )
            .into_response(),
    }
}
