use kode_tui::{
    input::terminal::{InputEvent, Key, KeyInput, Modifiers, PointerAction, PointerInput},
    theme::Theme,
    widgets::coffee::{Coffee, URL, button_width},
};
use ratatui::{buffer::Buffer, layout::Rect, style::Color};

fn click(x: u16, y: u16) -> InputEvent {
    InputEvent::Pointer(PointerInput {
        x,
        y,
        action: PointerAction::Down(crossterm::event::MouseButton::Left),
        modifiers: Modifiers::default(),
    })
}
fn key(key: Key) -> InputEvent {
    InputEvent::Key(KeyInput {
        key,
        modifiers: Modifiers::default(),
        repeat: false,
    })
}
fn text(buffer: &Buffer) -> String {
    buffer.content.iter().map(|cell| cell.symbol()).collect()
}

#[test]
fn button_sits_at_the_right_of_the_top_row_and_shrinks() {
    let mut coffee = Coffee::default();
    let mut buffer = Buffer::empty(Rect::new(0, 0, 100, 3));
    coffee.render_button(Rect::new(30, 0, 70, 1), &mut buffer);
    assert_eq!(coffee.button.right(), 100);
    assert_eq!(coffee.button.width, button_width(70));
    assert!(text(&buffer).contains("Buy Me a Coffee"));
    assert!(coffee.pressed(&click(99, 0)));
    assert!(!coffee.pressed(&click(99, 1)));
    assert!(button_width(40) < button_width(70));
    assert_eq!(button_width(5), 0);
}

#[test]
fn popup_draws_the_code_opens_the_link_and_closes() {
    let theme = Theme::compiled();
    let area = Rect::new(0, 0, 80, 24);
    let mut coffee = Coffee {
        open: true,
        ..Coffee::default()
    };
    let mut buffer = Buffer::empty(area);
    coffee.render_popup(area, &mut buffer, &theme);
    // 29 modules and a 2 module quiet zone, two module rows per cell.
    let code: Vec<_> = buffer
        .content
        .iter()
        .filter(|c| c.symbol() == "▀")
        .collect();
    assert_eq!(code.len(), 33 * 17);
    assert!(code.iter().any(|c| c.fg == Color::Rgb(0, 0, 0)));
    assert!(text(&buffer).contains(URL));
    assert!(coffee.dispatch_popup(&click(coffee.link.x, coffee.link.y)));
    assert!(coffee.dispatch_popup(&key(Key::Enter)));
    assert!(!coffee.dispatch_popup(&key(Key::Escape)));
    assert!(!coffee.open);
}

#[test]
fn small_window_offers_the_link_without_a_clipped_code() {
    let theme = Theme::compiled();
    let area = Rect::new(0, 0, 60, 15);
    let mut coffee = Coffee {
        open: true,
        ..Coffee::default()
    };
    let mut buffer = Buffer::empty(area);
    coffee.render_popup(area, &mut buffer, &theme);
    assert!(!text(&buffer).contains('▀'));
    assert!(text(&buffer).contains("Enlarge the window"));
    assert!(!coffee.link.is_empty());
}
