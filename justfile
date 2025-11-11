set dotenv-load

default:
  @just -l

run:
    cargo run

dev:
    watchexec just run

db-up:
  docker compose up -d

db-down:
  docker compose down

mig-create name:
    @sea-orm-cli migrate generate {{name}} --local-time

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
