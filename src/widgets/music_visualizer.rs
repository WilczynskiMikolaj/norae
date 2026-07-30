use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Widget}
};

pub struct MusicWidget;

impl Widget for MusicWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Block::bordered()
            .title(" Sterowanie ")
            .render(area, buf);
    }
}