use std::time::Duration;
use mpris::{PlaybackStatus, Player};
use crate::lyrics_state::LyricsState;

pub struct MusicState {
    title: String,
    album: String,
    artists: Vec<String>,
    position: Duration,
    duration: Duration,
    status: PlaybackStatus,
    lyrics: LyricsState
}

impl MusicState {

}

pub struct MprisClient{
    player:Player
}

impl MprisClient{
    fn sync_music(&self, state:&mut MusicState) -> Result<(), mpris::DBusError>{
        let metadata = self.player.get_metadata()?;

        state.title = metadata.title().unwrap_or("Unknown Title").to_owned();
        state.album = metadata.album_name().unwrap_or("Unknown Album").to_owned();
        state.artists = metadata.artists().unwrap_or_default().into_iter().map(|artist| artist.to_string()).collect();
        state.position = self.player.get_position().unwrap_or_default();
        state.duration = metadata.length().unwrap_or_default();
        state.status = self.player.get_playback_status().unwrap_or(PlaybackStatus::Stopped);


        Ok(())
    }
}