use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use x402_gateway::x402::{
    PaymentAuthorization, PaymentPayload, PaymentRequirements, SettleResult, VerifyResult,
    parse_atomic,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PaymentRequest {
    payment_payload: PaymentPayload,
    payment_requirements: PaymentRequirements,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let port = std::env::var("MOCK_FACILITATOR_PORT").unwrap_or_else(|_| "4402".to_string());
    let app = Router::new()
        .route("/supported", get(supported))
        .route("/verify", post(verify))
        .route("/settle", post(settle));

    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await?;
    println!("mock facilitator listening on http://127.0.0.1:{port}");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn supported() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "kinds": [
            {"x402Version": 2, "scheme": "exact", "network": "base-sepolia"},
            {"x402Version": 1, "scheme": "exact", "network": "base-sepolia"}
        ]
    }))
}

async fn verify(Json(request): Json<PaymentRequest>) -> Json<VerifyResult> {
    match check(&request.payment_payload, &request.payment_requirements) {
        Ok(auth) => Json(VerifyResult {
            is_valid: true,
            invalid_reason: None,
            invalid_message: None,
            payer: Some(auth.from),
        }),
        Err(reason) => Json(VerifyResult {
            is_valid: false,
            invalid_reason: Some(reason),
            invalid_message: None,
            payer: None,
        }),
    }
}

async fn settle(Json(request): Json<PaymentRequest>) -> Json<SettleResult> {
    match check(&request.payment_payload, &request.payment_requirements) {
        Ok(auth) => {
            let hash = Sha256::digest(auth.nonce.as_bytes());
            Json(SettleResult {
                success: true,
                error_reason: None,
                error_message: None,
                payer: Some(auth.from),
                transaction: format!("0x{}", hex::encode(hash)),
                network: request.payment_requirements.network,
                amount: None,
            })
        }
        Err(reason) => Json(SettleResult {
            success: false,
            error_reason: Some(reason),
            error_message: None,
            payer: None,
            transaction: String::new(),
            network: String::new(),
            amount: None,
        }),
    }
}

fn check(
    payload: &PaymentPayload,
    reqs: &PaymentRequirements,
) -> Result<PaymentAuthorization, String> {
    let auth = payload.authorization().map_err(|err| err.to_string())?;
    let required = parse_atomic(&reqs.amount)?;
    let value = parse_atomic(&auth.amount)?;

    if auth.nonce.is_empty() || auth.from.is_empty() {
        return Err("payment authorization is incomplete".to_string());
    }
    if value < required {
        return Err("payment amount is too low".to_string());
    }
    if !auth.to.eq_ignore_ascii_case(&reqs.pay_to) {
        return Err("payment recipient mismatch".to_string());
    }
    if let Some(asset) = &auth.asset {
        if !asset.eq_ignore_ascii_case(&reqs.asset) {
            return Err("payment asset mismatch".to_string());
        }
    }
    Ok(auth)
}
