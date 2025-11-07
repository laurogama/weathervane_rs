use clap::Parser;
use std::error::Error;
use weathervane::{deserialize, request, Weather};
#[derive(Parser)]
/// Shows the current weather for a given location.
struct Args {
    #[arg(short, required = true)]
    /// Example: "London,UK"
    location: Vec<String>,
    #[arg(short, long, env = "API_KEY", required = true)]
    /// Weatherstack API key
    api_key: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv().expect("Could not load .env");
    // let api_key = env::var("API_KEY").unwrap();
    let args = Args::parse().;
    let weather = get_weather(&args.location.join(" "), &args.api_key)?;
    println!("{weather}");
    Ok(())
}

fn get_weather(location: &str, access_key: &str) -> Result<Weather, Box<dyn Error>> {
    if location.is_empty() {
        panic!("Usage: weather <LOCATION>");
    }
    let response = request(location, access_key).send()?;
    let weather = deserialize(&response.text()?)?;
    Ok(weather)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use url::Host::Domain;

    #[test]
    fn request_builds_correct_request() {
        let req = request("London,UK", "dummy API key");
        let req = req.build().unwrap();
        assert_eq!(req.method(), "GET", "wrong method");
        let url = req.url();
        assert_eq!(
            url.host(),
            Some(Domain("api.weatherstack.com")),
            "wrong host"
        );
        assert_eq!(url.path(), "/current", "wrong path");
        let params: Vec<(_, _)> = url.query_pairs().collect();
        assert_eq!(
            params,
            vec![
                ("query".into(), "London,UK".into()),
                ("access_key".into(), "dummy API key".into())
            ],
            "wrong params"
        );
    }
    #[test]
    fn deserialize_extracts_correct_weather_from_json() {
        let json = fs::read_to_string("tests/data/ws.json").unwrap();
        let weather = deserialize(&json).unwrap();
        assert_eq!(
            weather,
            Weather {
                temperature: 26.1,
                summary: "Partly cloudy".into(),
            },
            "wrong weather"
        );
    }
}
