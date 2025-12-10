use tonic::{Request, Response, Status, transport::Server};

use hello_world::greeter_server::{Greeter, GreeterServer};
use hello_world::{HelloReply, HelloRequest};

use llm::llm_server::{Llm, LlmServer};
use llm::{LlmRequest, LlmResponse};

use anyhow::Result;

pub mod hello_world {
    tonic::include_proto!("helloworld");
}

pub mod llm {
    tonic::include_proto!("llm");
}

#[derive(Default, Debug)]
pub struct MyLlm {}

#[derive(Default)]
pub struct MyGreeter {}

#[tonic::async_trait]
impl Llm for MyLlm {
    async fn generate(
        &self,
        request: Request<LlmRequest>,
    ) -> Result<Response<LlmResponse>, Status> {
        let response = LlmResponse {
            response: format!("Generated response for {}", request.into_inner().prompt),
        };
        Ok(Response::new(response))
    }
}

#[tonic::async_trait]
impl Greeter for MyGreeter {
    async fn say_hello(
        &self,
        request: Request<HelloRequest>,
    ) -> Result<Response<HelloReply>, Status> {
        println!("Got a request from {:?}", request.remote_addr());

        let reply = hello_world::HelloReply {
            message: format!("Hello {}!", request.into_inner().name),
        };
        Ok(Response::new(reply))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse().unwrap();
    let greeter = MyGreeter::default();

    println!("GreeterServer listening on {addr}");

    Server::builder()
        .add_service(GreeterServer::new(greeter))
        .serve(addr)
        .await?;

    Ok(())
}
