use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Paragraph, Widget},
};

use crate::lyrics_database::Lyrics;

pub struct LyricsWidget<'a> {
    pub lyrics: Option<&'a Lyrics>,
}

impl Widget for LyricsWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered().title(" Lyrics ");
        let inner = block.inner(area);

        block.render(area, buf);

        let text = match self.lyrics {
            Some(lyrics) => {
                if let Some(plain) = lyrics.plain_lyrics.as_deref() {
                    plain
                        .lines()
                        .take(5)
                        .collect::<Vec<_>>()
                        .join("\n")
                } else {
                    "No plain lyrics".to_owned()
                }
            }
            None => "No lyrics loaded".to_owned(),
        };

        Paragraph::new(text).render(inner, buf);
    }
}