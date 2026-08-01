use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style},
    symbols,
    widgets::{LineGauge, Paragraph, Widget},
};

pub struct ProgressWidget;

impl Widget for ProgressWidget {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [current_time_area, gauge_area, song_time_area] =
            Layout::horizontal([
                Constraint::Length(5),
                Constraint::Min(10),
                Constraint::Length(5),
            ])
            .spacing(1)
            .areas(area);

        Paragraph::new("00:00")
            .alignment(Alignment::Center)
            .render(current_time_area, buf);

        LineGauge::default()
            .ratio(0.42)
            .filled_style(Style::default().fg(Color::LightRed))
            .unfilled_style(Style::default().fg(Color::DarkGray))
            .filled_symbol(symbols::line::THICK_HORIZONTAL)
            .unfilled_symbol(symbols::line::THICK_HORIZONTAL)
            .label("")
            .render(gauge_area, buf);

        Paragraph::new("04:00")
            .alignment(Alignment::Center)
            .render(song_time_area, buf);
    }
}