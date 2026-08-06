use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Stylize},
    widgets::{Paragraph, Widget},
};

use crate::music_state::MusicState;

pub struct TrackInfoWidget<'a> {
    pub music: &'a MusicState,
}

impl Widget for TrackInfoWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let artists = if self.music.artists.is_empty() {
            "Unknown artist".to_owned()
        } else {
            self.music.artists.join(", ")
        };

        let [title_area, artist_area, album_area] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(area);

        Paragraph::new(
            self.music
                .title
                .as_deref()
                .unwrap_or("Unknown title")
                .bold(),
        )
        .style(Color::Green)
        .render(title_area, buf);

        Paragraph::new(artists)
            .style(Color::Gray)
            .render(artist_area, buf);

        Paragraph::new(self.music.album.as_deref().unwrap_or("Unknown album"))
            .style(Color::DarkGray)
            .render(album_area, buf);
    }
}
