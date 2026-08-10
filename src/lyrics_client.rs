use crate::{
    lyrics_database::{Lyrics, LyricsDatabase},
    media_client::MediaClient,
    music_state::MusicState,
};

pub struct LyricsClient {
    lyrics: Option<Lyrics>,
    lrc_db: LyricsDatabase,
}

impl LyricsClient {
    pub fn new() -> rusqlite::Result<Self> {
        let lyrics_db = LyricsDatabase::open("lyrics.db")?;

        Ok(Self {
            lyrics: None,
            lrc_db: lyrics_db,
        })
    }

    pub fn fetch_lyrics(
        &mut self,
        music_state: &MusicState,
        media_client: &MediaClient,
    ) -> Result<Option<&Lyrics>, Box<dyn std::error::Error>> {
        let artist = music_state.artists.join(", ");

        let Some(title) = music_state.title.as_deref() else {
            self.lyrics = None;
            return Ok(None);
        };

        let Some(album) = music_state.album.as_deref() else {
            self.lyrics = None;
            return Ok(None);
        };

        let duration = music_state.duration.as_secs() as i64;

        if let Some(cached_lyrics) = self
            .lrc_db
            .get_song_lyrics(&artist, title, album, duration)?
        {
            self.lyrics = Some(cached_lyrics);

            return Ok(self.lyrics.as_ref());
        }

        let response =
            media_client.get_lyrics(&artist, title, duration as u64)?;

        let lyrics = Lyrics {
            plain_lyrics: response.plain_lyrics,
            synced_lyrics: response.synced_lyrics,
        };

        self.lrc_db.save_lyrics(
            &artist,
            title,
            album,
            duration,
            lyrics.plain_lyrics.as_deref(),
            lyrics.synced_lyrics.as_deref(),
        )?;

        self.lyrics = Some(lyrics);

        Ok(self.lyrics.as_ref())
    }

    pub fn lyrics(&self) -> Option<&Lyrics> {
        self.lyrics.as_ref()
    }
}