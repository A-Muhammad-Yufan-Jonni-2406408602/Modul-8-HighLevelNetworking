pub mod services {
    tonic::include_proto!("service");
}

use services::{payment_service_client::PaymentServiceClient, PaymentRequest,
transaction_service_client::TransactionServiceClient, TransactionRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = PaymentServiceClient::connect("http://[::1]:50051").await?;

    let request = tonic::Request::new(PaymentRequest {
        user_id: "user_123".to_string(),
        ammount: 100.00,
    });

    let response = client.proccess_payment(request).await?;

    println!("Payment response: {:?}", response.into_inner());

    let mut transaction_client = TransactionServiceClient::connect("http://[::1]:50051").await?;
    let transaction_request = tonic::Request::new(TransactionRequest {
        user_id: "user_123".to_string(),
    });

    let mut stream = transaction_client.get_transaction_history(transaction_request).await?.into_inner();
    while let Some(transaction) = stream.message().await? {
        println!("Transaction {:?}", transaction);
    }

    Ok(())
}