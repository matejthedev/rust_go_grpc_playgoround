use clap::{Parser, Subcommand};
use tonic::{transport::Server, Request, Response, Status};

use rust_greeter::greeter::v1::{
    greeter_service_client::GreeterServiceClient,
    greeter_service_server::{GreeterService, GreeterServiceServer},
    GreetRequest, GreetResponse,
};

#[derive(Parser)]
#[command(name = "rust-greeter")]
#[command(about = "A gRPC greeter service in Rust")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run as gRPC server
    Server {
        #[arg(long, default_value = "0.0.0.0:50051")]
        addr: String,
    },
    /// Run as gRPC client
    Client {
        #[arg(long, default_value = "http://127.0.0.1:50051")]
        addr: String,
        #[arg(long, default_value = "World")]
        name: String,
    },
}

#[derive(Debug, Default)]
pub struct MyGreeter {}

#[tonic::async_trait]
impl GreeterService for MyGreeter {
    async fn greet(
        &self,
        request: Request<GreetRequest>,
    ) -> Result<Response<GreetResponse>, Status> {
        let name = request.into_inner().name;
        println!("Received greet request for: {}", name);

        let reply = GreetResponse {
            message: format!("Hello, {}! (from Rust server)", name),
        };

        Ok(Response::new(reply))
    }
}

async fn run_server(addr: String) -> Result<(), Box<dyn std::error::Error>> {
    let addr = addr.parse()?;
    let greeter = MyGreeter::default();

    println!("Rust gRPC server listening on {}", addr);

    Server::builder()
        .add_service(GreeterServiceServer::new(greeter))
        .serve(addr)
        .await?;

    Ok(())
}

async fn run_client(addr: String, name: String) -> Result<(), Box<dyn std::error::Error>> {
    let mut client = GreeterServiceClient::connect(addr).await?;

    let request = Request::new(GreetRequest { name });
    let response = client.greet(request).await?;

    println!("Response: {}", response.into_inner().message);

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Server { addr } => run_server(addr).await?,
        Commands::Client { addr, name } => run_client(addr, name).await?,
    }

    Ok(())
}
