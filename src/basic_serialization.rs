use serde::{Serialize, Deserialize};
use serde_json;

#[derive(Serialize, Deserialize, Debug)]
struct User {
    name: String,
    email: String,
    birthdate: String,
}
fn main() {
    let user = User {name: "Vlada".to_string(),
        email:"spitkovska@gmail.com".to_string(),
        birthdate:"2004-09-09".to_string(),
    };
    let json = serde_json::to_string(&user).expect("Serialization error");
    println!("Serialized JSON: {}", json);
    let deserialized_user: User = serde_json::from_str(&json).expect("Deserialization error");
    println!("Deserialized user: {:?}", deserialized_user);
}