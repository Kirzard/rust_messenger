use shared::models::{User, Message, Chat};

fn main() {
	let user = User::new(String::from("Bob"), 200);
	let message = Message::new(user.id(), "Hello im Bob");
	let user2 = User::new(String::from("John"), 300);
	let message2 = Message::new(user2.id(), "Hello Bob im John");
	let mut chat00 = Chat::new(0);

	chat00.add_message(message);
	chat00.add_message(message2);

	println!("chat id:{}", chat00.id());
	for message in chat00.messages(){
		println!("id:{} \n {}\n\n",message.sender_id(), message.content());
	}
}