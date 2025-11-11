use std::env;
use std::time::Duration;

use anyhow::Context;
use async_graphql::{
    dynamic::Schema,
    http::{GraphQLPlaygroundConfig, playground_source},
};
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::{
    Router,
    extract::State,
    response::{self, IntoResponse},
    routing::get,
};
use dotenv::dotenv;
use sea_orm::{ConnectOptions, Database};
use seaography::{async_graphql, lazy_static::lazy_static};
use tokio::net::TcpListener;
// use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

lazy_static! {
    static ref URL: String = env::var("URL").unwrap_or("localhost:8000".into());
    static ref ENDPOINT: String = env::var("ENDPOINT").unwrap_or("/".into());
    static ref DATABASE_URL: String =
        env::var("DATABASE_URL").expect("DATABASE_URL environment variable not set");
    static ref DEPTH_LIMIT: Option<usize> = env::var("DEPTH_LIMIT").map_or(None, |data| Some(
        data.parse().expect("DEPTH_LIMIT is not a number")
    ));
    static ref COMPLEXITY_LIMIT: Option<usize> = env::var("COMPLEXITY_LIMIT")
        .map_or(None, |data| {
            Some(data.parse().expect("COMPLEXITY_LIMIT is not a number"))
        });
}

async fn graphql_playground() -> impl IntoResponse {
    response::Html(playground_source(GraphQLPlaygroundConfig::new(&*ENDPOINT)))
}

async fn graphql_handler(State(schema): State<Schema>, req: GraphQLRequest) -> GraphQLResponse {
    let req = req.into_inner();
    schema.execute(req).await.into()
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_test_writer()
        .init();

    let mut opt = ConnectOptions::new(&*DATABASE_URL);
    opt.max_connections(100)
        .min_connections(5)
        .connect_timeout(Duration::from_secs(8))
        .acquire_timeout(Duration::from_secs(8))
        .idle_timeout(Duration::from_secs(8))
        .max_lifetime(Duration::from_secs(8));

    let db = Database::connect(&*DATABASE_URL)
        .await
        .context("Failed to initialize database connection")?;

    let schema = api::query_root::schema(db, *DEPTH_LIMIT, *COMPLEXITY_LIMIT)?;

    let app = Router::new()
        .route(&*ENDPOINT, get(graphql_playground).post(graphql_handler))
        // .layer(TraceLayer::new_for_http())
        .with_state(schema);

    tracing::info!("Visit GraphQL Playground at http://{}", *URL);

    axum::serve(TcpListener::bind(&*URL).await?, app)
        .await
        .context("Could not start TcpListener.")
}
