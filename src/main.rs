// use std::io;

use crate::app::App;
use mpris::PlayerFinder;

mod app;
mod widgets;
mod music_state;
mod lyrics_state;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let finder = PlayerFinder::new()?;
    let player = finder.find_active()?;
    let p_metadata = player.get_metadata().unwrap();

    println!("Connected to: {}", player.identity());
    println!("Track title: {}", p_metadata.title().unwrap_or("Unknown"));
    println!("Image url: {}", p_metadata.art_url().unwrap_or("Unknown"));
    Ok(ratatui::run(|terminal| App::default().run(terminal))?)
}
