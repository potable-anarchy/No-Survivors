use macroquad::{
    audio::{load_sound_from_bytes, play_sound, PlaySoundParams},
    prelude::*,
};
use no_survivors::{input, level::Level, sound::SAMPLES, App};

fn config() -> Conf {
    Conf {
        window_title: "No Survivors".into(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        ..Default::default()
    }
}

fn buttons() -> u32 {
    use input::*;
    use KeyCode::*;
    let mut held = 0;
    for (key, flag) in [
        (A, LEFT),
        (Left, LEFT),
        (D, RIGHT),
        (Right, RIGHT),
        (W, UP),
        (Up, UP),
        (S, DOWN),
        (Down, DOWN),
        (Enter, ENTER),
        (Escape, MENU),
        (R, RETRY),
        (N, NEW_MAP),
        (P, PAUSE),
        (M, MUTE),
        (F, FULLSCREEN),
    ] {
        if is_key_down(key) || is_key_pressed(key) {
            held |= flag;
        }
    }
    if is_mouse_button_down(MouseButton::Left) || is_mouse_button_pressed(MouseButton::Left) {
        held |= FIRE;
    }
    held
}

fn load(path: &std::path::Path) -> Result<Level, String> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    if data.starts_with(b"MFU ARRAY") {
        Level::from_arr(
            &path.file_stem().unwrap_or_default().to_string_lossy(),
            &data,
        )
    } else {
        Level::from_json(&data)
    }
}

#[macroquad::main(config)]
async fn main() {
    let mut game = App::default();
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    game.set_next_seed(time.as_nanos() as u32);
    let mut args = std::env::args_os().skip(1);
    match args.next() {
        Some(flag) if flag == "--seed" => {
            let Some(seed) = args.next().and_then(|v| v.to_str()?.parse::<u32>().ok()) else {
                eprintln!("Expected --seed followed by a number from 0 to 4294967295");
                std::process::exit(1);
            };
            game.set_next_seed(seed);
            game.new_map();
        }
        Some(path) => match load(path.as_ref()) {
            Ok(level) => game.start(level),
            Err(e) => {
                eprintln!("Cannot load {path:?} — {e}");
                std::process::exit(1);
            }
        },
        None => {}
    }
    let mut audio = vec![];
    for (data, _) in SAMPLES {
        audio.push(
            load_sound_from_bytes(data)
                .await
                .expect("Invalid embedded Fusion sound"),
        );
    }
    let mut texture = Texture2D::empty();
    let mut fullscreen = false;
    loop {
        clear_background(Color::from_hex(0x0e1020));
        let sw = screen_width().max(1.);
        let sh = screen_height().max(1.);
        let w = (288. * sw / sh).round().clamp(320., 768.) as i32;
        let h = (320. * sh / sw).round().clamp(288., 600.) as i32;
        let scale = (sw / w as f32).min(sh / h as f32);
        let size = vec2(w as f32, h as f32) * scale;
        let origin = (vec2(sw, sh) - size) * 0.5;
        let mouse = (Vec2::from(mouse_position()) - origin) / scale;
        game.frame(get_frame_time(), w, h, buttons(), mouse.x, mouse.y);
        if game.actions & 2 != 0 {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        show_mouse(game.mode() != 1);
        for (i, sample) in audio.iter().enumerate() {
            if game.sounds & (1 << i) != 0 {
                play_sound(
                    sample,
                    PlaySoundParams {
                        looped: false,
                        volume: SAMPLES[i].1,
                    },
                );
            }
        }
        let bytes = &game.screen.pixels;
        if texture.width() != w as f32 || texture.height() != h as f32 {
            texture = Texture2D::from_rgba8(w as u16, h as u16, bytes);
            texture.set_filter(FilterMode::Nearest);
        } else {
            texture.update_from_bytes(w as u32, h as u32, bytes);
        }
        draw_texture_ex(
            &texture,
            origin.x,
            origin.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
        next_frame().await;
    }
}
