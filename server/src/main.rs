use shared::protocol::{ClientRequest, ServerResponse};
use std::net::TcpListener;
use std::io::{Write, BufReader, BufRead};

fn main() {
    let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
    let (stream, address) = listener.accept().unwrap();

    println!("stream: {:?}", stream);
    println!("address: {:?}", address);

    let mut buffer = String::new();
    let mut reader = BufReader::new(stream);
    let mut byte_read = reader.read_line(&mut buffer).unwrap();
    while byte_read != 0{
        let request: ClientRequest = serde_json::from_str(&buffer).unwrap();

        let response = match request {
            ClientRequest::Login { .. } => {
                ServerResponse::Login(Ok(1))
            },
            ClientRequest::Register { .. } => {
                ServerResponse::Register(Ok(2))
            },
            ClientRequest::SendMessage { .. } => {
                ServerResponse::SendMessage(Ok(3))
            },
        };

        let mut response_json = serde_json::to_string(&response).unwrap();
        response_json.push('\n');

        reader.get_mut().write_all(response_json.as_bytes()).unwrap();

        println!("Received: {:#?}", request);
        buffer.clear();
        byte_read = reader.read_line(&mut buffer).unwrap();
    }
}

