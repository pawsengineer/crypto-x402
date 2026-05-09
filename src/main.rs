use actix_web::{App, HttpResponse, HttpServer, web};
use serde::Deserialize;

#[derive(Deserialize)]
struct PriceQuery {
    token: Option<String>,
}

async fn price_handler(query: web::Query<PriceQuery>) -> HttpResponse {
    let token = query.token.clone().unwrap_or_else(|| "SOL".to_string());

    // Mock data (in production call Birdeye / Jupiter / CoinGecko API)
    let prices = match token.as_str() {
        "SOL" => serde_json::json!({ "price": 93.75, "change24h": 1.6 }),
        "BTC" => serde_json::json!({ "price": 80398.76, "change24h": 209.85 }),
        "ETH" => serde_json::json!({ "price": 2316.82, "change24h": 9.12 }),
        _ => serde_json::json!({ "price": 0.0, "change24h": 0.0 }),
    };

    HttpResponse::Ok().json(serde_json::json!({
        "token": token,
        "data": prices,
        "timestamp": chrono::Utc::now().to_rfc3339(),
    }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());

    println!("🚀 Crypto Price API running on http://localhost:{}", port);

    HttpServer::new(|| App::new().route("/price", web::get().to(price_handler)))
        .bind(format!("0.0.0.0:{}", port))?
        .run()
        .await
}
