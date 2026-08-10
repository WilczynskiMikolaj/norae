use std::{
    io,
    time::{Duration, Instant},
};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use image::DynamicImage;
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    widgets::{Block, Borders},
};
use ratatui_image::{picker::Picker, protocol::StatefulProtocol};

use crate::widgets::music_visualizer::MusicWidget;
use crate::widgets::progress::ProgressWidget;
use crate::widgets::track_info::TrackInfoWidget;
use crate::{lyrics_client::LyricsClient, widgets::lyrics::LyricsWidget};
use crate::{
    media_client::MediaClient,
    music_state::{MprisClient, MusicState},
};
use ratatui_image::StatefulImage;

use crate::cache::album_cover_cache_path;

pub struct App {
    mpris_client: MprisClient,
    music_state: MusicState,
    media_client: MediaClient,
    image_picker: Picker,
    cover_image: Option<StatefulProtocol>,
    lyrics_client: LyricsClient,
    exit: bool,
}

impl App {
    pub fn new(
        mpris_client: MprisClient,
        media_client: MediaClient,
        picker: Picker,
        lyrics_client: LyricsClient,
    ) -> Self {
        Self {
            mpris_client,
            music_state: MusicState::default(),
            lyrics_client: lyrics_client,
            media_client: media_client,
            image_picker: picker,
            cover_image: None,
            exit: false,
        }
    }

    pub fn run(
        &mut self,
        terminal: &mut DefaultTerminal,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let refresh_time = Duration::from_millis(500);
        let mut last_refresh = Instant::now();

        self.mpris_client.sync_music(&mut self.music_state)?;
        self.fetch_album_cover()?;
        self.lyrics_client
            .fetch_lyrics(&self.music_state, &self.media_client)?;

        while !self.exit {
            let timeout = refresh_time.saturating_sub(last_refresh.elapsed());

            if event::poll(timeout)? {
                self.handle_events()?;
            }

            if last_refresh.elapsed() >= refresh_time {
                let prev_art_url = self.music_state.album_cover.clone();

                self.mpris_client.sync_music(&mut self.music_state)?;

                if prev_art_url != self.music_state.album_cover {
                    self.fetch_album_cover()?;
                }

                // When song starts get lyrics
                // We ask sqlite czy ma informacje o tej piosence
                // If yes then we just have lyrics
                // If no we ask the lrclib or lyrics and then we add  the song to the databse
                // To display lyrics we get trim the synced lyrics text to get timestamps, also would be nice to add these elements to the vector so that we can easily display them
                // When we have these timestamps we compare them to current position and we display the lyrics that are the closest to the current timestamp
                // We can also change the refresh timestamp so that
                // !! Sprawdzmy czy jeszcze mpris to spotify bo w innym przypadku nie ma sensu przeciez spprawdzac czego kolwiek

                last_refresh = Instant::now();
            }

            terminal.draw(|frame| self.draw(frame))?;
        }

        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        let [main_area, progress_area] =
            Layout::vertical([Constraint::Min(5), Constraint::Length(5)]).areas(frame.area());

        let [track_info_area, music_lyrics_area] =
            Layout::horizontal([Constraint::Percentage(35), Constraint::Percentage(65)])
                .areas(main_area);

        let [music_area, lyrics_area] =
            Layout::vertical([Constraint::Percentage(20), Constraint::Percentage(80)])
                .areas(music_lyrics_area);

        let [album_cover_area, track_text_area] =
            Layout::vertical([Constraint::Percentage(65), Constraint::Min(3)])
                .areas(track_info_area);

        frame.render_widget(
            LyricsWidget {
                lyrics: self.lyrics_client.lyrics(),
            },
            lyrics_area,
        );
        frame.render_widget(MusicWidget, music_area);

        if let Some(album_cover) = self.cover_image.as_mut() {
            frame.render_stateful_widget(StatefulImage::default(), album_cover_area, album_cover);
        } else {
            frame.render_widget(
                Block::default()
                    .borders(Borders::RIGHT | Borders::BOTTOM)
                    .title(" No cover "),
                album_cover_area,
            );
        }

        frame.render_widget(
            TrackInfoWidget {
                music: &self.music_state,
            },
            track_text_area,
        );

        frame.render_widget(ProgressWidget, progress_area);
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event);
            }
            _ => {}
        }

        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') | KeyCode::Esc => {
                self.exit = true;
            }
            _ => {}
        }
    }

    fn load_album_cover(&self, url: &str) -> color_eyre::Result<DynamicImage> {
        let path = album_cover_cache_path(url)?;

        if path.exists() {
            return Ok(image::open(path)?);
        }

        let image = self.media_client.get_album_cover(url)?;

        image.save_with_format(&path, image::ImageFormat::Png)?;

        Ok(image)
    }

    fn fetch_album_cover(&mut self) -> color_eyre::Result<()> {
        let Some(art_url) = self.music_state.album_cover.as_deref() else {
            self.cover_image = None;
            return Ok(());
        };

        let image = self.load_album_cover(art_url)?;
        let protocol = self.image_picker.new_resize_protocol(image);

        self.cover_image = Some(protocol);
        Ok(())
    }
}
