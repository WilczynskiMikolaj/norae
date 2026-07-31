// use std::io;

use crate::app::App;
use crate::music_state::MprisClient;
mod app;
mod lyrics_client;
mod lyrics_database;
mod music_state;
mod widgets;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let finder = mpris::PlayerFinder::new()?;
    let player = finder.find_active()?;
    let mpris = MprisClient::new(player);

    let mut app = App::new(mpris);

    ratatui::run(|terminal| app.run(terminal))?;

    Ok(())
}
