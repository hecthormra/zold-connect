use macroquad::prelude::*;

const BG: Color = Color::new(0.035, 0.055, 0.09, 1.0);
const PANEL: Color = Color::new(0.075, 0.12, 0.18, 1.0);
const CYAN: Color = Color::new(0.25, 0.78, 1.0, 1.0);
const MUTED: Color = Color::new(0.62, 0.70, 0.80, 1.0);

fn centered(text: &str, y: f32, size: f32, color: Color) {
    let dims = measure_text(text, None, size as u16, 1.0);
    draw_text(text, (screen_width() - dims.width) * 0.5, y, size, color);
}

#[macroquad::main("ZOLD Connect")]
async fn main() {
    let mut taps: u32 = 0;
    let mut message = "Preparando o acesso seguro...".to_string();
    let mut settled = false;

    loop {
        clear_background(BG);
        let w = screen_width();
        let h = screen_height();

        centered("ZOLD CONNECT", h * 0.16, 34.0, CYAN);
        centered("ACESSO REMOTO • MODO BETA", h * 0.16 + 30.0, 14.0, MUTED);

        let card_w = (w - 40.0).min(440.0);
        let card_x = (w - card_w) * 0.5;
        let card_y = h * 0.29;
        draw_rectangle(card_x, card_y, card_w, h * 0.43, PANEL);
        centered("CENTRAL DE AUTORIZAÇÃO", card_y + 38.0, 17.0, WHITE);
        centered("Seu dispositivo, suas regras.", card_y + 68.0, 15.0, MUTED);

        let button_w = (card_w - 48.0).min(320.0);
        let button_h = 62.0;
        let base_x = (w - button_w) * 0.5;
        let base_y = card_y + h * 0.20;
        let wiggle = if !settled && taps < 3 {
            ((get_time() * 11.0).sin() as f32) * 9.0
        } else { 0.0 };
        let button_x = base_x + wiggle;
        draw_rectangle(button_x, base_y, button_w, button_h, CYAN);
        let label = if settled { "INICIAR LOGIN GITHUB" } else { "ACESSAR" };
        let dims = measure_text(label, None, 22, 1.0);
        draw_text(label, button_x + (button_w - dims.width) * 0.5, base_y + 39.0, 22.0, BG);

        let (mx, my) = mouse_position();
        let clicked = is_mouse_button_pressed(MouseButton::Left)
            && mx >= button_x && mx <= button_x + button_w
            && my >= base_y && my <= base_y + button_h;

        if clicked {
            if !settled {
                taps += 1;
                message = match taps {
                    1 => "ACESSO NEGADO! ... calma, foi o teste 😂".into(),
                    2 => "O botão está tentando escapar 🤣".into(),
                    _ => "Pegou! Agora falando sério:".into(),
                };
                if taps >= 3 { settled = true; }
            } else {
                message = "Login ainda não está ligado ao app. Aguardando integração OAuth.".into();
            }
        }

        centered(&message, card_y + h * 0.20 + 100.0, 15.0, WHITE);
        centered("Acesso real só após autenticação GitHub.", card_y + h * 0.20 + 128.0, 12.0, MUTED);

        let footer_y = (h - 44.0).max(card_y + h * 0.43 + 35.0);
        centered("ZOLD • Rust Android", footer_y, 13.0, MUTED);
        centered("Nenhum shell é aberto nesta versão demonstrativa.", footer_y + 20.0, 11.0, MUTED);

        next_frame().await;
    }
}
