use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
pub enum ClientRequest {
    Login{username : String, password : String},
    Register{username : String, password : String},
    SendMessage{dest : u32, message : String},
}

#[derive(Serialize, Deserialize, Debug)]
pub enum ServerResponse {
    Login(Result<u32, String>),
    Register(Result<u32, String>),
    SendMessage(Result<u32, String>)
}
