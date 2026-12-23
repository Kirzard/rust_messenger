use shared::protocol::{ClientRequest, ServerResponse};
use std::net::{TcpStream, TcpListener};
use std::io::{Write, BufReader, BufRead};

fn main() {
    let mut requests = Vec::new();
    let request1 = ClientRequest::SendMessage {
        dest: 10,
        message: String::from("Hello world"),
    };
    let request2 = ClientRequest::SendMessage {
        dest: 13,
        message: String::from("bye"),
    };
    let request3 = ClientRequest::SendMessage {
        dest: 18,
        message: String::from("ok"),
    };

    requests.push(request1);
    requests.push(request2);
    requests.push(request3);
    
    let mut stream = TcpStream::connect("127.0.0.1:7878").unwrap();
    let mut buffer = String::new();
    let mut reader = BufReader::new(stream);

    for request in requests{
        let mut request_json = serde_json::to_string(&request).unwrap();
        request_json.push('\n');
        reader.get_mut().write_all(request_json.as_bytes()).unwrap();
        buffer.clear();
        reader.read_line(&mut buffer).unwrap();
        let request: ServerResponse = serde_json::from_str(&buffer).unwrap();
        println!("Received: {:#?}", request);
    }
}