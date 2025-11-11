set dotenv-load
set dotenv-required

default:
    @just --list

run:
    cargo run

dev:
    watchexec just run

db-up:
    docker compose up -d

db-down:
    docker compose down

db-reset:
    @sea-orm-cli migrate fresh
    psql $DATABASE_URL -f sql/seed_data.sql

mig-create name:
    @sea-orm-cli migrate generate {{ name }} --local-time

mig-generate:
    @sea-orm-cli generate entity \
        --output-dir entity/src \
        --lib \
        --entity-format dense \
        --seaography

seaog-generate:
    @seaography-cli \
      --output-dir api \
      --entities entity/src \
      --framework axum \
      --database-url $DATABASE_URL \
      api

db-cli:
    pgcli $DATABASE_URL

db-cli2:
    psql $DATABASE_URL
