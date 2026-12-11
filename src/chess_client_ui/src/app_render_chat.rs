//! Командный чат 2v2: панель слева от доски, поле ввода под списком.

use crate::app::{
    App, ChatLine, Phase, SETUP_FIELD_BG, SETUP_FIELD_BORDER,
    SETUP_FIELD_BORDER_FOCUS, SETUP_TEXT, SETUP_TEXT_DIM, SETUP_TITLE,
    NAME_NORMAL,
};
use crate::app::render_board::{fill_rect_rgba, outline_rect_rgba};
use chess_logic::GameMode;
use tiny_skia::Color as SkColor;

// --- Свободные функции: только чтение App, без &mut ---

pub(crate) fn chat_visible(app: &App) -> bool {
    app.phase == Phase::Playing
    && app.state.as_ref().map_or(false, |st| st.mode == GameMode::Team2v2)
    && !app.waiting_for_opponent
}

pub(crate) fn chat_panel_rect(app: &App) -> (f32, f32, f32, f32) {
    let x = app.layout.chat_x as f32;
    let w = app.layout.chat_w as f32;

    // Сверху оставляем 80px (чтобы влезли часы и имена).
    let pad_top = 80.0;
    // Снизу оставляем больше места (например, 130px), чтобы не перекрывать
    // кнопки "Сдаться", "Отказать" и нижние часы.
    let pad_bottom = 130.0;

    let y = app.layout.top() + pad_top;
    let h = app.layout.board_h as f32 - pad_top - pad_bottom;

    (x, y, w, h)
}

pub(crate) fn chat_input_rect(app: &App) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = chat_panel_rect(app);
    let pad = 10.0;
    let input_h = 30.0;
    let send_w = 36.0;
    let input_w = w - 2.0 * pad - send_w - 6.0;
    let input_y = y + h - pad - input_h;
    (x + pad, input_y, input_w, input_h)
}

pub(crate) fn chat_send_rect(app: &App) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = chat_panel_rect(app);
    let pad = 10.0;
    let input_h = 30.0;
    let send_w = 36.0;
    let send_x = x + w - pad - send_w;
    let send_y = y + h - pad - input_h;
    (send_x, send_y, send_w, input_h)
}

pub(crate) fn rect_contains(rect: (f32, f32, f32, f32), x: f32, y: f32) -> bool {
    let (rx, ry, rw, rh) = rect;
    x >= rx && x < rx + rw && y >= ry && y < ry + rh
}

fn chat_messages_rect(app: &App) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = chat_panel_rect(app);
    let pad = 10.0;
    let title_h = 30.0;
    let input_h = 30.0;
    let msg_x = x + pad;
    let msg_y = y + pad + title_h;
    let msg_w = w - 2.0 * pad;
    let msg_h = h - pad - title_h - input_h - pad - 2.0 * pad;
    (msg_x, msg_y, msg_w, msg_h)
}

// --- Методы на App: всё, что мутирует self.text / self.pixmap ---

impl App {
    pub(crate) fn render_chat(&mut self) {
        let (px, py, pw, ph) = chat_panel_rect(self);

        fill_rect_rgba(&mut self.pixmap, px, py, pw, ph, 25, 25, 35, 255);
        outline_rect_rgba(&mut self.pixmap, px, py, pw, ph, SETUP_FIELD_BORDER, 2.0);

        let title = "Командный чат";
        let title_size = 16.0;
        let tw = self.text.text_width(title, title_size);
        self.text.draw_text(
            &mut self.pixmap,
            title,
            px + (pw - tw) / 2.0,
                            py + 10.0 + title_size,
                            title_size,
                            SkColor::from_rgba8(SETUP_TITLE.0, SETUP_TITLE.1, SETUP_TITLE.2, 255),
        );

        self.render_chat_messages();

        // Поле ввода.
        let (ix, iy, iw, ih) = chat_input_rect(self);
        let border = if self.chat.focused {
            SETUP_FIELD_BORDER_FOCUS
        } else {
            SETUP_FIELD_BORDER
        };
        fill_rect_rgba(
            &mut self.pixmap,
            ix, iy, iw, ih,
            SETUP_FIELD_BG.0, SETUP_FIELD_BG.1, SETUP_FIELD_BG.2, 255,
        );
        outline_rect_rgba(&mut self.pixmap, ix, iy, iw, ih, border, 2.0);

        let input_size = 15.0;
        let text_color = if self.chat.input.is_empty() {
            SkColor::from_rgba8(SETUP_TEXT_DIM.0, SETUP_TEXT_DIM.1, SETUP_TEXT_DIM.2, 255)
        } else {
            SkColor::from_rgba8(SETUP_TEXT.0, SETUP_TEXT.1, SETUP_TEXT.2, 255)
        };
        let display: &str = if self.chat.input.is_empty() {
            "(сообщение…)"
        } else {
            &self.chat.input
        };
        self.text.draw_text(
            &mut self.pixmap,
            display,
            ix + 8.0,
            iy + ih / 2.0 + input_size / 2.0 - 2.0,
            input_size,
            text_color,
        );

        // Кнопка «→».
        let (sx, sy, sw, sh) = chat_send_rect(self);
        fill_rect_rgba(&mut self.pixmap, sx, sy, sw, sh, 60, 100, 160, 255);
        outline_rect_rgba(&mut self.pixmap, sx, sy, sw, sh, (140, 180, 240), 2.0);
        let arrow = "→";
        let aw = self.text.text_width(arrow, 18.0);
        self.text.draw_text(
            &mut self.pixmap,
            arrow,
            sx + (sw - aw) / 2.0,
                            sy + sh / 2.0 + 6.0,
                            18.0,
                            SkColor::from_rgba8(255, 255, 255, 255),
        );
    }

    fn render_chat_messages(&mut self) {
        let (x, y, w, h) = chat_messages_rect(self);
        let line_size = 14.0;
        let line_h = line_size + 4.0;
        let max_visible = (h / line_h).floor() as usize;
        if max_visible == 0 {
            return;
        }

        let total = self.chat.lines.len();
        let end = total.saturating_sub(self.chat.scroll_back);
        let start = end.saturating_sub(max_visible);

        // Клонируем нужный срез, чтобы не держать borrow на self.chat,
        // пока мутируем self.text / self.pixmap.
        let lines: Vec<ChatLine> = self.chat.lines[start..end].to_vec();

        let mut cy = y;
        for line in &lines {
            self.draw_chat_line(line, x, cy, w, line_size);
            cy += line_h;
        }
    }

    fn draw_chat_line(&mut self, line: &ChatLine, x: f32, y: f32, w: f32, size: f32) {
        let prefix = format!("{}: ", line.from_name);
        let prefix_w = self.text.text_width(&prefix, size);

        let prefix_color = if line.is_own {
            SkColor::from_rgba8(140, 200, 255, 255)
        } else {
            SkColor::from_rgba8(SETUP_TEXT_DIM.0, SETUP_TEXT_DIM.1, SETUP_TEXT_DIM.2, 255)
        };
        self.text.draw_text(&mut self.pixmap, &prefix, x, y + size, size, prefix_color);

        let text_color = if line.is_own {
            SkColor::from_rgba8(200, 230, 255, 255)
        } else {
            SkColor::from_rgba8(NAME_NORMAL.0, NAME_NORMAL.1, NAME_NORMAL.2, 255)
        };
        let avail = w - prefix_w;
        let mut clipped = String::new();
        for ch in line.text.chars() {
            let candidate = format!("{clipped}{ch}");
            if self.text.text_width(&candidate, size) > avail {
                break;
            }
            clipped.push(ch);
        }
        self.text.draw_text(
            &mut self.pixmap,
            &clipped,
            x + prefix_w,
            y + size,
            size,
            text_color,
        );
    }
}
