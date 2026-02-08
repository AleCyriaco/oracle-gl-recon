use clap::{Parser, Subcommand};
use oracle_gl_recon::{db, import, recon, web};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "oracle-gl-recon")]
#[command(about = "Conciliacao contabil Oracle R12 - AR/AP/CE vs GL")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Importar CSV para tabela de staging
    Import {
        /// Modulo: gl, ar, ap, ce
        #[arg(short, long)]
        module: String,
        /// Caminho do arquivo CSV
        #[arg(short, long)]
        file: PathBuf,
        /// Limpar tabela antes de importar
        #[arg(long, default_value_t = false)]
        truncate: bool,
    },
    /// Executar conciliacao
    Run {
        /// Modulo: ar, ap, ce, all
        #[arg(short, long)]
        module: String,
    },
    /// Gerar relatorio
    Report {
        /// Modulo: ar, ap, ce
        #[arg(short, long)]
        module: String,
        /// Filtrar por status: MATCHED, PARTIAL, UNMATCHED
        #[arg(short, long)]
        status: Option<String>,
    },
    /// Iniciar dashboard web
    Serve {
        /// Porta do servidor
        #[arg(short, long, default_value_t = 3000)]
        port: u16,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let pool = db::connect().await?;

    match cli.command {
        Commands::Import {
            module,
            file,
            truncate,
        } => {
            if truncate {
                println!("Limpando tabela {}...", module);
                db::truncate_staging(&pool, &module).await?;
            }
            println!("Importando {} de {}...", module, file.display());
            let count = import::import_csv(&pool, &module, &file).await?;
            println!("{} registros importados com sucesso.", count);
        }
        Commands::Run { module } => {
            println!("Executando conciliacao: {}...", module);
            db::reset_matched(&pool, &module).await?;
            let summary = recon::run_recon(&pool, &module).await?;
            println!();
            println!("=== Resultado: {} ===", summary.module.to_uppercase());
            println!("  Total:       {}", summary.total);
            println!("  Conciliados: {} ", summary.matched);
            println!("  Parciais:    {}", summary.partial);
            println!("  Pendentes:   {}", summary.unmatched);
            if summary.total > 0 {
                let pct = summary.matched * 100 / summary.total;
                println!("  Taxa:        {}%", pct);
            }
        }
        Commands::Report { module, status } => {
            let status_filter = status.as_deref().unwrap_or("UNMATCHED");
            println!(
                "=== Relatorio {} - {} ===\n",
                module.to_uppercase(),
                status_filter
            );

            let rows: Vec<ReportRow> = sqlx::query_as(
                "SELECT rr.id, rr.subledger_id, rr.gl_line_id, rr.match_type, rr.score, rr.status, rr.notes
                 FROM recon_results rr
                 JOIN recon_runs ru ON ru.id = rr.run_id
                 WHERE rr.module = $1 AND rr.status = $2
                 AND ru.run_date = (SELECT MAX(run_date) FROM recon_runs WHERE module = $1)
                 ORDER BY rr.id",
            )
            .bind(&module)
            .bind(status_filter)
            .fetch_all(&pool)
            .await?;

            if rows.is_empty() {
                println!("  Nenhum item encontrado.");
            } else {
                println!(
                    "  {:>6}  {:>12}  {:>10}  {:<20}  {:>5}  {}",
                    "ID", "Subledger", "GL Line", "Tipo Match", "Score", "Notas"
                );
                println!("  {}", "-".repeat(80));
                for r in &rows {
                    println!(
                        "  {:>6}  {:>12}  {:>10}  {:<20}  {:>4}%  {}",
                        r.id,
                        r.subledger_id,
                        r.gl_line_id
                            .map(|v| v.to_string())
                            .unwrap_or("-".to_string()),
                        r.match_type.as_deref().unwrap_or("-"),
                        r.score.unwrap_or(0),
                        r.notes.as_deref().unwrap_or("")
                    );
                }
                println!("\n  Total: {} itens", rows.len());
            }
        }
        Commands::Serve { port } => {
            println!("Dashboard em http://localhost:{}", port);
            let app = web::create_router(pool);
            let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
            axum::serve(listener, app).await?;
        }
    }

    Ok(())
}

#[derive(sqlx::FromRow)]
struct ReportRow {
    id: i64,
    subledger_id: i64,
    gl_line_id: Option<i64>,
    match_type: Option<String>,
    score: Option<i32>,
    status: String,
    notes: Option<String>,
}
