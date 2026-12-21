use spin_sdk::http::Request;
use spin_sdk::http_service;

#[http_service]
async fn hello_world(_req: Request) -> &'static str {
    "Hello, Spin"
}
