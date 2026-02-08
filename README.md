# Oracle GL Recon

Sistema de conciliacao contabil automatica entre subledgers (AR, AP, CE) e o General Ledger do Oracle E-Business Suite R12.

Extrai dados do Oracle via SQL, importa no PostgreSQL (Docker) e executa conciliacao automatica com 6 niveis de matching. Inclui CLI e dashboard web.

## Arquitetura

```
Oracle R12 ──(SQL scripts)──> CSV ──(import)──> PostgreSQL (Docker)
                                                      │
                                                Rust Engine
                                               /     |      \
                                          Matching  Scoring  Reports
                                              │
                                         Web Dashboard
```

## Modulos suportados

- **AR** (Accounts Receivable) - Transacoes de clientes, recebimentos
- **AP** (Accounts Payable) - Faturas de fornecedores, pagamentos
- **CE** (Cash Management) - Extratos bancarios, conciliacao bancaria

## Niveis de matching automatico

| Nivel | Metodo | Score |
|-------|--------|-------|
| 1 | Link direto (`gl_sl_link_id`) | 100% |
| 2 | Valor exato + Conta + Data | 95% |
| 3 | Valor exato + Conta + Periodo | 85% |
| 4 | Valor exato + Source/Category | 75% |
| 5 | Fuzzy match na descricao | 60-80% |
| 6 | Agrupamento por valor | 50-70% |

## Pre-requisitos

- [Rust](https://rustup.rs/)
- [Docker](https://www.docker.com/)

## Instalacao

```bash
git clone https://github.com/AleCyriaco/oracle-gl-recon.git
cd oracle-gl-recon
docker compose up -d
cargo build --release
```

## Uso

### 1. Extrair dados do Oracle

Execute os scripts SQL no Oracle R12 (ajuste os periodos):

```
sql/oracle/extract_gl.sql   → gl_lines.csv
sql/oracle/extract_ar.sql   → ar_entries.csv
sql/oracle/extract_ap.sql   → ap_entries.csv
sql/oracle/extract_ce.sql   → ce_entries.csv
```

### 2. Importar CSVs

```bash
oracle-gl-recon import --module gl --file data/gl_lines.csv --truncate
oracle-gl-recon import --module ar --file data/ar_entries.csv --truncate
oracle-gl-recon import --module ap --file data/ap_entries.csv --truncate
oracle-gl-recon import --module ce --file data/ce_entries.csv --truncate
```

### 3. Executar conciliacao

```bash
oracle-gl-recon run --module all
```

Saida:
```
=== Resultado: ALL ===
  Total:       1250
  Conciliados: 1180
  Parciais:    35
  Pendentes:   35
  Taxa:        94%
```

### 4. Relatorios

```bash
# Itens pendentes do AR
oracle-gl-recon report --module ar --status UNMATCHED

# Matches parciais do AP
oracle-gl-recon report --module ap --status PARTIAL
```

### 5. Dashboard web

```bash
oracle-gl-recon serve --port 3000
```

Acesse `http://localhost:3000` para visualizar:
- Resumo por modulo com percentual conciliado
- Lista de resultados com filtros por status
- Detalhe lado a lado (subledger vs GL)

## Estrutura do projeto

```
oracle-gl-recon/
├── docker-compose.yml          # PostgreSQL 16
├── sql/
│   ├── oracle/                 # Scripts de extracao Oracle R12
│   │   ├── extract_gl.sql
│   │   ├── extract_ar.sql
│   │   ├── extract_ap.sql
│   │   └── extract_ce.sql
│   └── postgres/
│       ├── schema.sql          # Tabelas de staging + reconciliacao
│       └── views.sql           # Views de relatorio
├── templates/                  # HTML do dashboard
├── src/
│   ├── main.rs                 # CLI (clap)
│   ├── lib.rs
│   ├── db.rs                   # Conexao PostgreSQL
│   ├── import.rs               # Importacao CSV
│   ├── recon/
│   │   ├── mod.rs              # Motor de conciliacao
│   │   ├── scoring.rs          # Fuzzy matching
│   │   ├── ar_gl.rs            # AR ↔ GL
│   │   ├── ap_gl.rs            # AP ↔ GL
│   │   └── ce_gl.rs            # CE ↔ GL
│   └── web/
│       ├── mod.rs
│       └── routes.rs           # API + paginas (axum)
└── data/                       # CSVs (gitignored)
```

## Configuracao

A conexao com o banco usa a variavel `DATABASE_URL`. Padrao:

```
postgres://recon:recon123@localhost:5432/gl_recon
```

## API

| Endpoint | Metodo | Descricao |
|----------|--------|-----------|
| `/api/summary` | GET | Resumo por modulo |
| `/api/recon/{module}` | GET | Resultados (filtro: `?status=UNMATCHED`) |
| `/api/run/{module}` | POST | Executar conciliacao |

## Licenca

MIT
