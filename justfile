set dotenv-load

default:
  @just -l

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
    @seaography-cli -o api \
      -e entity/src \
      --framework axum \
      --database-url $DATABASE_URL \
      api
