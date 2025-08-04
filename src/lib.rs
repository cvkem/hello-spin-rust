use spin_sdk::http::{IntoResponse, Request, Response};
use spin_sdk::http_component;

/// A simple Spin HTTP component.
#[http_component]
fn handle_hello_rust(req: Request) -> anyhow::Result<impl IntoResponse> {
    println!("Handling request to {:?}", req.header("spin-full-url"));
    Ok(Response::builder()
        .status(200)
        .header("content-type", "text/html")
        .body("<!DOCTYPE html><html><head></head><body>Hello World!\nThis is a hello from <h1>WASM</h1> via <quote>spin up</quote>.</body></html>")
        .build())
}
