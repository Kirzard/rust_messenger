pub enum ClientRequest {
    Login{username : String, password : String},
    Register{username : String, password : String},
    SendMessage{dest : u32, message : String},
}

pub enum ServerResponse {
    Login(Result<u32, String>),
    Register(Result<u32, String>),
    SendMessage(Result<u32, String>)
}
