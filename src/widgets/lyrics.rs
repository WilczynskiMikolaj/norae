use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Widget}
};

pub struct LyricsWidget;

impl Widget for LyricsWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Block::bordered()
            .title(" Lyrics ")
            .render(area, buf);
    }
}