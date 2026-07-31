use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    widgets::Widget,
};

use crate::music_state::{MprisClient, MusicState};
use crate::widgets::lyrics::LyricsWidget;
use crate::widgets::music_visualizer::MusicWidget;
use crate::widgets::progress::ProgressWidget;
use crate::widgets::track_info::TrackInfoWidget;

#[derive(Debug)]
pub struct App {
    mpris_client: MprisClient,
    music_state: MusicState,
    exit: bool,
}

impl App {
    pub fn new(mpris_client: MprisClient) -> Self {
        Self {
            mpris_client,
            music_state: MusicState::default(),
            exit: false,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<(), Box<dyn std::error::Error>> {
        self.mpris_client.sync_music(&mut self.music_state)?;

        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }

        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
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
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        /*
            Najpierw dzielimy cały ekran pionowo:

            ┌─────────────────────────────┐
            │ Progress                    │
            ├─────────────────────────────┤
            │ Main                        │
            │                             │
            └─────────────────────────────┘
        */
        let [progress_area, main_area] =
            Layout::vertical([Constraint::Length(5), Constraint::Min(5)]).areas(area);

        /*
            Następnie dzielimy main_area poziomo:

            ┌──────────────┬──────────────────────┐
            │ Track info   │ MusicLyrics          │
            │              │                      │
            │              │                      │
            └──────────────┴──────────────────────┘
        */
        let [track_info_area, music_lyrics_area] =
            Layout::horizontal([Constraint::Percentage(35), Constraint::Percentage(65)])
                .areas(main_area);

        /*
            Następnie dzielimy MusicLyrics Pionowo:

            ┌─────────────────────────────┐
            │ Music                       │
            ├─────────────────────────────┤
            │ Lyrics                      │
            │                             │
            └─────────────────────────────┘
        */

        let [music_area, lyrics_area] =
            Layout::vertical([Constraint::Percentage(20), Constraint::Percentage(80)])
                .areas(music_lyrics_area);

        ProgressWidget.render(progress_area, buf);
        TrackInfoWidget.render(track_info_area, buf);
        MusicWidget.render(music_area, buf);
        LyricsWidget.render(lyrics_area, buf);
    }
}
