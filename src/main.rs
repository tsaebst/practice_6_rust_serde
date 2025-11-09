use chrono::NaiveDate;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json;

#[derive(Debug, Serialize, Deserialize)]
struct Event {
    name: String,
    #[serde(serialize_with = "serialize_date", deserialize_with = "deserialize_date")]
    date: String,
}

// i wasnt sure whether i shoukd proceed with suggested code, or make my own part here, so i have sticked to 
//the second option
//my custom serialization is from yyyy-mm-dd to dd*mm*yyyy
fn serialize_date<S>(date: &str, serializer: S) -> Result<S::Ok, S::Error>
where S: Serializer,
{
    // treat inner string as yyyy-mm-dd
    let parsed = NaiveDate::parse_from_str(date, "%Y-%m-%d")
.map_err(serde::ser::Error::custom)?;//trying to create this str into  date in new format
    //if not then err. map_err to convert ParseError into serde expected error type so ? can work
    let container = parsed.format("%d*%m*%Y").to_string();//change format
    serializer.serialize_str(&container)//from json to str   
}

// deserialization dd.mm.yyyy to yyyy-mm-dd
//same logic in general
fn deserialize_date<'de, D>(deserializer: D) -> Result<String, D::Error>
where D: Deserializer<'de>,
{
    let container = String::deserialize(deserializer)?;
    let parsed = NaiveDate::parse_from_str(&container, "%d*%m*%Y").map_err(serde::de::Error::custom)?; 
    Ok(parsed.format("%Y-%m-%d").to_string())//return str to initial date format from json
}

fn main() {
    let event = Event {
        name: "Концерт".to_string(),
        date: "2024-11-15".to_string(),
    };

    let json = serde_json::to_string(&event).expect("Помилка серіалізації");
    println!("Серіалізований JSON з кастомною датою: {}", json);

    let deserialized_event: Event = serde_json::from_str(&json).expect("Помилка десеріалізації");
    println!("Десеріалізована подія: {:?}", deserialized_event);
}
