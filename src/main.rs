use std::net::TcpListener;
use actix_web::dev::Server;
use actix_web::HttpServer;
use zero2prod::run;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;
    // `run` devuelve un `Server`; al hacer `.await` obtienes `std::io::Result<()>`
    run(listener)?.await
}