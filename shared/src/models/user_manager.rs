use super::User;
use std::collections::HashMap;
use std::collections::hash_map::Entry;

pub struct Users{
	map :HashMap<u32, User>,
	next_id: u32,
}

impl Users{
	pub fn new() -> Users{
		Users{map : HashMap::new(),
		next_id: 1}
	}

	pub fn add_user(&mut self, user: User) -> bool {
		match self.map.entry(user.id()) {
			Entry::Vacant(entry) => {
				entry.insert(user);
				true
			}
			Entry::Occupied(_) => {
				false
			}
    	}
	}

	pub fn create_user(&mut self, new_name: String) -> bool {
		let valid_id = self.get_valid_id();
		let user = User::new(new_name, valid_id);
		self.add_user(user)
	}

	pub fn get_user(&self, id: u32) -> Option<&User>{
		self.map.get(&id)
	}

	pub fn get_valid_id(&mut self) -> u32{
		while self.map.contains_key(&self.next_id){
			self.next_id += 1
		}
		return self.next_id
	}

	pub fn remove_user(&mut self, id: u32) -> Option<User>{
		self.map.remove(&id)
	}

	pub fn rename_user(&mut self, id: u32, new_name: &str) -> bool{
		match self.map.get_mut(&id) {
			Some(user) => {
				user.rename(new_name)
				true
			}
			None => {
				false
			}
    	}
	}

	pub fn get_all_users(&self) -> Vec<&User> {
		self.map.values().collect()
	}
}