use std::time::Duration;
use mpris::{PlaybackStatus, Player};

#[derive(Debug)]
pub struct MusicState {
    title: String,
    album: String,
    artists: Vec<String>,
    position: Duration,
    duration: Duration,
    status: PlaybackStatus,
    album_cover: String,
}

impl Default for MusicState {
    fn default() -> Self {
        Self {
            title: "Unknown Title".to_owned(),
            album: "Unknown Album".to_owned(),
            album_cover: "Unknown Album Cover".to_owned(),
            artists: Vec::new(),
            position: Duration::ZERO,
            duration: Duration::ZERO,
            status: PlaybackStatus::Stopped,        }
    }
}

#[derive(Debug)]
pub struct MprisClient{
    player:Player
}

impl MprisClient{
    pub fn new(player: Player) -> Self {
        Self { player }
    }


    pub fn sync_music(&self, state:&mut MusicState) -> Result<(), mpris::DBusError>{
        let metadata = self.player.get_metadata()?;

        state.title = metadata.title().unwrap_or("Unknown Title").to_owned();
        state.album = metadata.album_name().unwrap_or("Unknown Album").to_owned();
        state.artists = metadata.artists().unwrap_or_default().into_iter().map(|artist| artist.to_string()).collect();
        state.position = self.player.get_position().unwrap_or_default();
        state.duration = metadata.length().unwrap_or_default();
        state.status = self.player.get_playback_status().unwrap_or(PlaybackStatus::Stopped);
        state.album_cover = metadata.art_url().unwrap_or("Unknown").to_owned();


        Ok(())
    }
}
