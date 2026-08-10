// use std::io;

use ratatui_image::picker::{Picker};

use crate::app::App;
use crate::lyrics_client::LyricsClient;
use crate::media_client::MediaClient;
use crate::music_state::MprisClient;
mod app;
mod lyrics_client;
mod lyrics_database;
mod music_state;
mod widgets;
mod media_client;
mod cache;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let finder = mpris::PlayerFinder::new()?;
    let player = finder.find_active()?;
    let mpris = MprisClient::new(player);
    let media_client = MediaClient::new()?;
    let picker = Picker::from_query_stdio()?;
    let lyrics_client = LyricsClient::new()?;


    let mut app = App::new(mpris, media_client, picker, lyrics_client);

    ratatui::run(|terminal| app.run(terminal))?;

    Ok(())
}
