#[tokio::main]
async fn main() -> std::io::Result<()> {
    let address = std::env::var("AEROSPACLE_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("Aerospacle is running at http://{}", listener.local_addr()?);
    axum::serve(listener, aerospacle::router()).await
}
