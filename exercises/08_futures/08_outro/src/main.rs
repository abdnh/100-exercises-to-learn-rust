use std::error::Error;

use outro_08::api::start_server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    start_server().await
}
