use image::DynamicImage;
use reqwest::blocking::Client;
use color_eyre::eyre::Result;

#[derive(Debug)]

pub struct MediaClient {
    client: Client,
}

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct LyricsResponse {
    #[serde(rename = "plainLyrics")]
    pub plain_lyrics: Option<String>,

    #[serde(rename = "syncedLyrics")]
    pub synced_lyrics: Option<String>,
}


impl MediaClient {
    pub fn new() -> Result<Self, reqwest::Error> {
        let client = Client::builder()
            .user_agent("NoraeTerminalMusic v0.1.0 (https://github.com/WilczynskiMikolaj/norae)")
            .build()?;
        Ok(Self { client })
    }

    pub fn get_album_cover(&self, url: &str) -> Result<DynamicImage> {
        let img_bytes = self.client.get(url).send()?.error_for_status()?.bytes()?;
        let image = image::load_from_memory(&img_bytes)?;
        Ok(image)
    }

    pub fn get_lyrics(
        &self,
        artist: &str,
        title: &str,
        duration: u64,
    ) -> Result<LyricsResponse, Box<dyn std::error::Error>> {
        let response = self
            .client
            .get("https://lrclib.net/api/get")
            .query(&[
                ("artist_name", artist),
                ("track_name", title),
                ("duration", &duration.to_string()),
            ])
            .send()?
            .error_for_status()?
            .json::<LyricsResponse>()?;

        Ok(response)
    }
}
