pub mod services {
    tonic::include_proto!("service");
}

use tonic::transport::{Channel, channel};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio::sync::mpsc::{Sender, Receiver};
use tokio::io::{self, AsyncBufReadExt};
use services::{payment_service_client::PaymentServiceClient, PaymentRequest,
transaction_service_client::TransactionServiceClient, TransactionRequest,
chat_service_client::ChatServiceClient, ChatMessage};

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

    let channel = Channel::from_static("http://[::1]:50051").connect().await?;
    let mut chat_client = ChatServiceClient::new(channel);
    let (tx, rx): (Sender<ChatMessage>, Receiver<ChatMessage>) = mpsc::channel(32);

    tokio::spawn(async move {
        let mut stdn = io::stdin();
        let mut reader = io::BufReader::new(&mut stdn).lines();

        while let Ok(Some(line)) = reader.next_line().await {
            if line.trim().is_empty() {
                continue;
            }

            let msg = ChatMessage {
                user_id: "user_123".to_string(),
                message: line,
            };
            if tx.send(msg).await.is_err() {
                eprint!("Failed to send message to server");
                break;
            }
        }
    });

    let chat_request = ReceiverStream::new(rx);
    let mut response_stream = chat_client.chat(chat_request).await?.into_inner();
    
    while let Some(response) = response_stream.message().await? {
        println!("Server says: {:?}", response);
    }
    Ok(())
}