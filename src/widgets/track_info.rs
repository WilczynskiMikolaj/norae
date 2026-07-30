use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, Widget}
};

pub struct TrackInfoWidget;

impl Widget for TrackInfoWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Block::bordered()
            .title(" Aktualny utwór ")
            .render(area, buf);
    }
}