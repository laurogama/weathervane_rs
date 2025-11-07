use reqwest::blocking::RequestBuilder;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt::Display;


#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Weather {
    pub temperature: f64,
    pub summary: String,
}
impl Display for Weather {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {:.1}ºC", self.summary, self.temperature)
    }
}
pub fn deserialize(json: &String) -> Result<Weather, Box<dyn std::error::Error>> {
    let val: Value = serde_json::from_str(json)?;
    let temperature = val.pointer("/current/temperature").and_then(Value::as_f64);
    let summary = val
        .pointer("/current/weather_descriptions/0")
        .and_then(Value::as_str);
    Ok(Weather {
        temperature: temperature.unwrap_or(0.0),
        summary: summary.unwrap_or("").to_string(),
    })
}
pub fn request(location: &str, api_key: &str) -> RequestBuilder {
    reqwest::blocking::Client::new()
        .get("https://api.weatherstack.com/current")
        .query(&[("query", location), ("access_key", &api_key)])
}
