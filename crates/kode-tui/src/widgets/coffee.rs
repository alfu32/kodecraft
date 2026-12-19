//! The "Buy Me a Coffee" button and its QR code popup.
use super::controls::draw_text;
use crate::{
    input::terminal::{InputEvent, Key, PointerAction},
    layout::centered,
    theme::Theme,
};
use crossterm::event::MouseButton;
use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Clear, Widget},
};
use unicode_width::UnicodeWidthStr;

pub const URL: &str = "https://buymeacoffee.com/alfu32";
const LABEL: &str = " ☕ Buy Me a Coffee ";
const COMPACT: &str = " ☕ ";
const YELLOW: Color = Color::Rgb(255, 221, 0);
const DARK: Color = Color::Rgb(0, 0, 0);
const LIGHT: Color = Color::Rgb(255, 255, 255);
/// Light modules around the code, which scanners need to find it.
const QUIET: usize = 2;
/// Version 3, level M code for `https://www.buymeacoffee.com/alfu32`.
#[rustfmt::skip]
const QR: [&str; 29] = [
    "#######.#.#.#.#####...#######",
    "#.....#.#####......##.#.....#",
    "#.###.#.#.##...##...#.#.###.#",
    "#.###.#..####...##..#.#.###.#",
    "#.###.#.##.##.##.###..#.###.#",
    "#.....#..#..#...##....#.....#",
    "#######.#.#.#.#.#.#.#.#######",
    ".........##..#.#.............",
    "#..#######.#.#.#.###.#..#.###",
    "...#.#..#.####.#####...##.##.",
    "##.#.##.##...#.##....#.#..#..",
    "##...#....####.######....#..#",
    "#.#.#.###.##.#.#....#.##....#",
    "##.##.....##.###..#..##.#####",
    ".##...#..#####.#.####.##..#.#",
    "#.####....#........######.#.#",
    ".###.###..#.#.###...#....#...",
    "###.##...###.###..####..#.##.",
    "##.####...#....##..#.#...#..#",
    "###.##.#.###..###..###.####..",
    "##.#.##..#.#.#####.#########.",
    "........#.#...##.##.#...##...",
    "#######.#...#.##.#.##.#.##...",
    "#.....#.#.#.#.#..#.##...#..#.",
    "#.###.#.##.#.##.#.########.##",
    "#.###.#.#.##.#.####.##.#....#",
    "#.###.#..#.#..##.#...#.##.###",
    "#.....#..##..##.#....#.#.##.#",
    "#######.#.#.#.##...##...##...",
];
/// Terminal cells: one column per module and one row per two modules.
const QR_WIDTH: u16 = (QR.len() + 2 * QUIET) as u16;
const QR_HEIGHT: u16 = QR_WIDTH.div_ceil(2);

#[derive(Debug, Default)]
pub struct Coffee {
    pub open: bool,
    pub button: Rect,
    pub link: Rect,
}

/// Columns the button takes at the right of a top row this wide.
pub fn button_width(row: u16) -> u16 {
    if row >= 60 {
        LABEL.width() as u16
    } else if row >= 8 {
        COMPACT.width() as u16
    } else {
        0
    }
}

fn dark(x: usize, y: usize) -> bool {
    x.checked_sub(QUIET)
        .zip(y.checked_sub(QUIET))
        .and_then(|(x, y)| QR.get(y)?.as_bytes().get(x))
        == Some(&b'#')
}

impl Coffee {
    pub fn render_button(&mut self, row: Rect, buffer: &mut Buffer) {
        let width = button_width(row.width);
        self.button = if width == 0 || row.height == 0 {
            Rect::default()
        } else {
            Rect::new(row.right() - width, row.y, width, 1)
        };
        if self.button.is_empty() {
            return;
        }
        let label = if width as usize == LABEL.width() {
            LABEL
        } else {
            COMPACT
        };
        Clear.render(self.button, buffer);
        let style = Style::new()
            .fg(DARK)
            .bg(YELLOW)
            .add_modifier(Modifier::BOLD);
        draw_text(self.button, buffer, label, style);
    }

    pub fn render_popup(&mut self, area: Rect, buffer: &mut Buffer, theme: &Theme) {
        self.link = Rect::default();
        if !self.open {
            return;
        }
        // Borders, the code, a gap, the link and the key hint.
        let full = area.width >= QR_WIDTH + 2 && area.height >= QR_HEIGHT + 5;
        let modal = if full {
            centered(area, QR_WIDTH + 6, QR_HEIGHT + 5)
        } else {
            centered(area, QR_WIDTH + 6, 7)
        };
        Clear.render(modal, buffer);
        buffer.set_style(modal, theme.style("content"));
        Block::new()
            .borders(Borders::ALL)
            .title(" ☕ Buy Me a Coffee ")
            .render(modal, buffer);
        let inner = Block::new().borders(Borders::ALL).inner(modal);
        if inner.is_empty() {
            return;
        }
        let line = |offset: u16| {
            Rect::new(inner.x, inner.y.saturating_add(offset), inner.width, 1).intersection(inner)
        };
        let text = if full {
            let left = inner.x + (inner.width - QR_WIDTH) / 2;
            for row in 0..QR_HEIGHT {
                for column in 0..QR_WIDTH {
                    let color = |y: u16| {
                        if dark(column.into(), y.into()) {
                            DARK
                        } else {
                            LIGHT
                        }
                    };
                    buffer[(left + column, inner.y + row)]
                        .set_symbol("▀")
                        .set_style(Style::new().fg(color(row * 2)).bg(color(row * 2 + 1)));
                }
            }
            QR_HEIGHT + 1
        } else {
            draw_text(
                line(0),
                buffer,
                "Enlarge the window for the QR code",
                theme.style("content"),
            );
            2
        };
        let row = line(text);
        let width = (URL.width() as u16).min(row.width);
        self.link = Rect::new(row.x + (row.width - width) / 2, row.y, width, row.height);
        let style = theme.style("content").add_modifier(Modifier::UNDERLINED);
        draw_text(self.link, buffer, URL, style);
        draw_text(
            line(text + 1),
            buffer,
            "Enter: open in browser | Esc: close",
            theme.style("content"),
        );
    }

    /// Handles input while the popup is open. Returns true to open [`URL`].
    pub fn dispatch_popup(&mut self, event: &InputEvent) -> bool {
        match event {
            InputEvent::Key(input) if input.key == Key::Escape => self.open = false,
            InputEvent::Key(input) => return input.key == Key::Enter,
            InputEvent::Pointer(pointer)
                if pointer.action == PointerAction::Down(MouseButton::Left) =>
            {
                let point = Position::new(pointer.x, pointer.y);
                if self.link.contains(point) {
                    return true;
                }
                if self.button.contains(point) {
                    self.open = false;
                }
            }
            _ => {}
        }
        false
    }

    pub fn pressed(&self, event: &InputEvent) -> bool {
        matches!(event, InputEvent::Pointer(pointer)
            if pointer.action == PointerAction::Down(MouseButton::Left)
                && self.button.contains(Position::new(pointer.x, pointer.y)))
    }
}
