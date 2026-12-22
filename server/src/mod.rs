use std::net::TcpStream;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

struct ConnectedUser {
    id: u32,
    connection_id: u64,
    stream: TcpStream,
}

struct ConnectedUsers {
    HashMap<u32, Vec<ConnectedUser>>,
}

impl ConnectedUsers{
    pub fn new() -> ConnectedUsers{
		ConnectedUsers{map : HashMap::new()}
	}

    pub fn add_connected_user(&mut self, user: ConnectedUser){
        match self.map.entry(user.id) {
			Entry::Vacant(entry) => {
                let mut vec = Vec::new();
                vec.push(user);
				entry.insert(vec);
			}
			Entry::Occupied(mut entry) => {
                entry.get_mut().push(user);
			}
    	}
    }

    pub fn remove_connected_user(&mut self, user: ConnectedUser)->Result<(), String>{
        match self.map.entry(user.id) {
			Entry::Vacant(entry) => {
                Err(String::from({user.id} + "is not connected"))
			}
			Entry::Occupied(mut entry) => {
                

                Ok()
			}
    	}
    }
}