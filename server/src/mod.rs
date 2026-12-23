use std::net::TcpStream;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

struct ConnectedUser {
    id: u32,
    connection_id: u64,
    stream: TcpStream,
}

struct ConnectedUsers {
    map: HashMap<u32, Vec<ConnectedUser>>,
    next_connection_id: u64,
}

impl ConnectedUsers{
    pub fn new() -> ConnectedUsers{
		ConnectedUsers{map : HashMap::new(), next_connection_id : 1}
	}

    pub fn add_connected_user(&mut self, mut user: ConnectedUser){
        user.connection_id = self.next_connection_id;
        self.next_connection_id += 1;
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

    pub fn remove_connected_user(&mut self, user_id: u32, connection_id: u64) -> Result<(), String> {
        match self.map.entry(user_id) {
            Entry::Vacant(_) => {
                Err(format!("User {user_id} is not connected"))
            }
            Entry::Occupied(mut entry) => {
                let connections = entry.get_mut();

                if let Some(index) = connections.iter().position(|connection| {
                    connection.connection_id == connection_id
                }) {
                    connections.remove(index);
                    if connections.is_empty() {
                        entry.remove();
                    }
                    Ok(())
                } else {
                    Err(format!("Connection {connection_id} not found for user {user_id}"))
                }
            }
        }
    }

    get_connected_users(&self, user_id: u32) -> Option<&Vec<ConnectedUser>>{
        self.map.get(&user_id)
    }
}