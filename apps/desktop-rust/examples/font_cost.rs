use iced::{
    Font, Size,
    advanced::{
        Text,
        graphics::text::Paragraph,
        text::{Paragraph as _, Shaping},
    },
};
fn main() {
    for pass in 0..2 {
        for content in ["JARVIS", "🚀", "你好", "e\u{301}", "世界", "😃"] {
            let now = std::time::Instant::now();
            let p = Paragraph::with_text(Text {
                content,
                font: Font::with_name("Segoe UI"),
                bounds: Size::new(100., 32.),
                size: 13.0.into(),
                shaping: Shaping::Advanced,
                line_height: Default::default(),
                align_x: iced::advanced::text::Alignment::Left,
                align_y: iced::alignment::Vertical::Top,
                wrapping: Default::default(),
            });
            println!(
                "{pass} {content} {:.3} ms width {}",
                now.elapsed().as_secs_f64() * 1000.,
                p.min_bounds().width
            );
        }
    }
}
