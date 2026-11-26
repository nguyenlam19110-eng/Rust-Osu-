use macroquad::prelude::*;

// Không gian chơi ảo chuẩn 16:9, tự động co giãn đẹp trên mọi màn hình Android & PC
const VIRTUAL_W: f32 = 1280.0;
const VIRTUAL_H: f32 = 720.0;

// Cửa sổ chấm điểm (giây)
const HIT_WINDOW_300: f64 = 0.055;
const HIT_WINDOW_100: f64 = 0.110;
const HIT_WINDOW_50: f64 = 0.165;

#[derive(Clone, Copy, PartialEq)]
enum ScreenState {
    Menu,
    Playing,
    Result,
}

#[derive(Clone, Copy)]
struct DifficultyConfig {
    name: &'static str,
    subtitle: &'static str,
    bpm: f64,
    approach_time: f64,
    circle_radius: f32,
    note_count: usize,
    accent: Color,
}

const DIFFICULTIES: [DifficultyConfig; 3] = [
    DifficultyConfig {
        name: "WARMUP FLOW",
        subtitle: "Easy  |  115 BPM  |  AR 8.0",
        bpm: 115.0,
        approach_time: 0.90,
        circle_radius: 52.0,
        note_count: 42,
        accent: Color::new(0.25, 0.85, 0.65, 1.0),
    },
    DifficultyConfig {
        name: "NEON JUMP STREAM",
        subtitle: "Normal  |  148 BPM  |  AR 9.0",
        bpm: 148.0,
        approach_time: 0.72,
        circle_radius: 46.0,
        note_count: 64,
        accent: Color::new(0.25, 0.72, 1.00, 1.0),
    },
    DifficultyConfig {
        name: "HYPER RUST SPEED",
        subtitle: "Insane  |  182 BPM  |  AR 9.8",
        bpm: 182.0,
        approach_time: 0.56,
        circle_radius: 42.0,
        note_count: 88,
        accent: Color::new(1.00, 0.35, 0.65, 1.0),
    },
];

const COMBO_COLORS: [Color; 4] = [
    Color::new(1.00, 0.38, 0.68, 1.0), // Pink osu!
    Color::new(0.24, 0.78, 1.00, 1.0), // Cyan
    Color::new(0.68, 0.42, 1.00, 1.0), // Violet
    Color::new(1.00, 0.76, 0.25, 1.0), // Gold
];

#[derive(Clone)]
enum HitKind {
    Circle,
    Slider {
        end_x: f32,
        end_y: f32,
        duration: f64,
        started: bool,
        tracking_touch_id: Option<u64>,
        tracked_time: f64,
    },
}

#[derive(Clone)]
struct HitObject {
    x: f32,
    y: f32,
    time: f64,
    number: usize,
    color_idx: usize,
    kind: HitKind,
    resolved: bool,
}

struct HitFeedback {
    x: f32,
    y: f32,
    text: &'static str,
    color: Color,
    spawn_time: f64,
}

struct TouchRipple {
    x: f32,
    y: f32,
    color: Color,
    spawn_time: f64,
}

struct Viewport {
    scale: f32,
    offset_x: f32,
    offset_y: f32,
}

impl Viewport {
    fn current() -> Self {
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / VIRTUAL_W).min(sh / VIRTUAL_H);
        let offset_x = (sw - VIRTUAL_W * scale) * 0.5;
        let offset_y = (sh - VIRTUAL_H * scale) * 0.5;
        Self {
            scale,
            offset_x,
            offset_y,
        }
    }

    fn to_virtual(&self, sx: f32, sy: f32) -> Vec2 {
        vec2((sx - self.offset_x) / self.scale, (sy - self.offset_y) / self.scale)
    }

    fn to_screen(&self, vx: f32, vy: f32) -> Vec2 {
        vec2(self.offset_x + vx * self.scale, self.offset_y + vy * self.scale)
    }
}

struct GameSession {
    diff_idx: usize,
    notes: Vec<HitObject>,
    feedbacks: Vec<HitFeedback>,
    ripples: Vec<TouchRipple>,
    start_time: f64,
    score: u64,
    combo: u32,
    max_combo: u32,
    count_300: u32,
    count_100: u32,
    count_50: u32,
    count_miss: u32,
    hp: f32,
}

impl GameSession {
    fn new(diff_idx: usize) -> Self {
        let cfg = DIFFICULTIES[diff_idx];
        let notes = generate_beatmap(cfg);
        Self {
            diff_idx,
            notes,
            feedbacks: Vec::new(),
            ripples: Vec::new(),
            start_time: get_time(),
            score: 0,
            combo: 0,
            max_combo: 0,
            count_300: 0,
            count_100: 0,
            count_50: 0,
            count_miss: 0,
            hp: 1.0,
        }
    }

    fn accuracy(&self) -> f32 {
        let total = self.count_300 + self.count_100 + self.count_50 + self.count_miss;
        if total == 0 {
            return 100.0;
        }
        let weighted = (self.count_300 * 300 + self.count_100 * 100 + self.count_50 * 50) as f32;
        (weighted / (total as f32 * 300.0)) * 100.0
    }

    fn grade(&self) -> (&'static str, Color) {
        let acc = self.accuracy();
        if self.count_miss == 0 && self.count_100 == 0 && self.count_50 == 0 {
            ("SS", Color::new(1.0, 0.85, 0.25, 1.0))
        } else if acc >= 95.0 && self.count_miss == 0 {
            ("S", Color::new(1.0, 0.82, 0.30, 1.0))
        } else if acc >= 90.0 {
            ("A", Color::new(0.30, 0.92, 0.55, 1.0))
        } else if acc >= 80.0 {
            ("B", Color::new(0.30, 0.72, 1.0, 1.0))
        } else if acc >= 70.0 {
            ("C", Color::new(0.80, 0.45, 1.0, 1.0))
        } else {
            ("D", Color::new(1.0, 0.35, 0.35, 1.0))
        }
    }

    fn register_hit(&mut self, x: f32, y: f32, pts: u64, label: &'static str, color: Color, now: f64) {
        if pts > 0 {
            self.combo += 1;
            if self.combo > self.max_combo {
                self.max_combo = self.combo;
            }
            self.score += pts * (1 + self.combo as u64 / 10);
            self.hp = (self.hp + 0.04).min(1.0);
            match pts {
                300 => self.count_300 += 1,
                100 => self.count_100 += 1,
                _ => self.count_50 += 1,
            }
        } else {
            self.combo = 0;
            self.count_miss += 1;
            self.hp = (self.hp - 0.12).max(0.0);
        }

        self.feedbacks.push(HitFeedback {
            x,
            y,
            text: label,
            color,
            spawn_time: now,
        });
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Rust Osu! Mobile Engine".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        fullscreen: true,
        sample_count: 4,
        platform: macroquad::miniquad::conf::Platform {
            swap_interval: Some(0),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn generate_beatmap(cfg: DifficultyConfig) -> Vec<HitObject> {
    let mut notes = Vec::with_capacity(cfg.note_count);
    let beat = 60.0 / cfg.bpm;
    let mut t = 1.4;
    let mut combo_num = 1usize;
    let mut color_idx = 0usize;

    let mut prev_x = 640.0f32;
    let mut prev_y = 360.0f32;

    for i in 0..cfg.note_count {
        let phase = (i as f32) * 0.78;
        let pattern = (i / 8) % 4;

        let (x, y) = match pattern {
            // Quỹ đạo vòng cung mượt
            0 => (
                640.0 + phase.cos() * 290.0,
                365.0 + (phase * 0.85).sin() * 195.0,
            ),
            // Nhảy chéo (Jump pattern)
            1 => {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let vy = 220.0 + ((i % 4) as f32) * 95.0;
                (640.0 + side * (220.0 + ((i % 3) as f32) * 70.0), vy)
            }
            // Stream gần nhau nối tiếp
            2 => {
                let step_angle = (i as f32) * 0.45;
                let nx = (prev_x + step_angle.cos() * 92.0).clamp(210.0, 1070.0);
                let ny = (prev_y + step_angle.sin() * 78.0).clamp(165.0, 565.0);
                (nx, ny)
            }
            // Hình số 8 (Infinity flow)
            _ => (
                640.0 + (phase * 0.7).sin() * 350.0,
                365.0 + (phase * 1.4).sin() * 185.0,
            ),
        };

        // Mỗi 6 nốt tạo 1 Slider để trải nghiệm kéo mượt như osu!lazer
        let is_slider = i > 2 && i % 6 == 0 && i + 1 < cfg.note_count;
        if is_slider {
            let dir = if x < 640.0 { 1.0 } else { -1.0 };
            let end_x = (x + dir * 210.0).clamp(180.0, 1100.0);
            let end_y = (y + if y < 360.0 { 110.0 } else { -110.0 }).clamp(150.0, 580.0);
            let duration = beat * 1.0;

            notes.push(HitObject {
                x,
                y,
                time: t,
                number: combo_num,
                color_idx,
                kind: HitKind::Slider {
                    end_x,
                    end_y,
                    duration,
                    started: false,
                    tracking_touch_id: None,
                    tracked_time: 0.0,
                },
                resolved: false,
            });

            t += duration + beat * 0.75;
            prev_x = end_x;
            prev_y = end_y;
        } else {
            notes.push(HitObject {
                x,
                y,
                time: t,
                number: combo_num,
                color_idx,
                kind: HitKind::Circle,
                resolved: false,
            });

            // Stream nhịp nhanh hơn một chút ở pattern 2
            let step = if pattern == 2 { beat * 0.55 } else { beat * 0.85 };
            t += step;
            prev_x = x;
            prev_y = y;
        }

        combo_num += 1;
        if combo_num > 8 {
            combo_num = 1;
            color_idx = (color_idx + 1) % COMBO_COLORS.len();
        }
    }

    notes
}

fn point_in_rect(p: Vec2, x: f32, y: f32, w: f32, h: f32) -> bool {
    p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h
}

fn draw_centered_text(vp: &Viewport, text: &str, vx: f32, vy: f32, size: f32, color: Color) {
    let scaled_size = (size * vp.scale).max(10.0);
    let dims = measure_text(text, None, scaled_size as u16, 1.0);
    let pos = vp.to_screen(vx, vy);
    draw_text(
        text,
        pos.x - dims.width * 0.5,
        pos.y + dims.height * 0.35,
        scaled_size,
        color,
    );
}

// Thu thập tất cả các điểm chạm mới (hỗ trợ đa điểm Android + chuột/phím Z, X trên PC)
fn collect_taps(vp: &Viewport) -> Vec<(Option<u64>, Vec2)> {
    let mut taps = Vec::new();

    for touch in touches() {
        if touch.phase == TouchPhase::Started {
            taps.push((Some(touch.id), vp.to_virtual(touch.position.x, touch.position.y)));
        }
    }

    let mouse_clicked = is_mouse_button_pressed(MouseButton::Left)
        || is_mouse_button_pressed(MouseButton::Right)
        || is_key_pressed(KeyCode::Z)
        || is_key_pressed(KeyCode::X);

    if mouse_clicked {
        let (mx, my) = mouse_position();
        taps.push((None, vp.to_virtual(mx, my)));
    }

    taps
}

// Tìm vị trí ngón tay / chuột đang giữ cho Slider
fn active_pointer_pos(vp: &Viewport, touch_id: Option<u64>) -> Option<Vec2> {
    if let Some(id) = touch_id {
        for touch in touches() {
            if touch.id == id
                && matches!(
                    touch.phase,
                    TouchPhase::Started | TouchPhase::Stationary | TouchPhase::Moved
                )
            {
                return Some(vp.to_virtual(touch.position.x, touch.position.y));
            }
        }
        None
    } else if is_mouse_button_down(MouseButton::Left)
        || is_mouse_button_down(MouseButton::Right)
        || is_key_down(KeyCode::Z)
        || is_key_down(KeyCode::X)
    {
        let (mx, my) = mouse_position();
        Some(vp.to_virtual(mx, my))
    } else {
        None
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // Tắt giả lập chuột từ chạm để đa điểm (multi-touch) trên Android không bị đếm đôi
    simulate_mouse_with_touch(false);

    let mut state = ScreenState::Menu;
    let mut session = GameSession::new(0);

    loop {
        let vp = Viewport::current();
        let taps = collect_taps(&vp);

        clear_background(Color::from_rgba(12, 13, 20, 255));

        // Vẽ khung vùng chơi chuẩn 16:9
        let frame_tl = vp.to_screen(0.0, 0.0);
        draw_rectangle(
            frame_tl.x,
            frame_tl.y,
            VIRTUAL_W * vp.scale,
            VIRTUAL_H * vp.scale,
            Color::from_rgba(18, 20, 30, 255),
        );

        match state {
            ScreenState::Menu => {
                draw_centered_text(
                    &vp,
                    "RUST OSU! MOBILE",
                    640.0,
                    115.0,
                    62.0,
                    Color::new(1.0, 0.40, 0.70, 1.0),
                );
                draw_centered_text(
                    &vp,
                    "Native Rust Engine  |  Multi-Touch  |  Uncapped FPS",
                    640.0,
                    170.0,
                    24.0,
                    Color::from_rgba(185, 195, 220, 255),
                );

                for (idx, diff) in DIFFICULTIES.iter().enumerate() {
                    let bx = 260.0;
                    let by = 235.0 + (idx as f32) * 135.0;
                    let bw = 760.0;
                    let bh = 108.0;

                    let p = vp.to_screen(bx, by);
                    draw_rectangle(
                        p.x,
                        p.y,
                        bw * vp.scale,
                        bh * vp.scale,
                        Color::from_rgba(28, 32, 48, 255),
                    );
                    draw_rectangle(p.x, p.y, 12.0 * vp.scale, bh * vp.scale, diff.accent);
                    draw_rectangle_lines(
                        p.x,
                        p.y,
                        bw * vp.scale,
                        bh * vp.scale,
                        2.5 * vp.scale,
                        diff.accent,
                    );

                    draw_centered_text(&vp, diff.name, bx + bw * 0.5, by + 40.0, 34.0, WHITE);
                    draw_centered_text(
                        &vp,
                        diff.subtitle,
                        bx + bw * 0.5,
                        by + 78.0,
                        22.0,
                        Color::from_rgba(190, 200, 220, 255),
                    );

                    for &(_, tap_pos) in &taps {
                        if point_in_rect(tap_pos, bx, by, bw, bh) {
                            session = GameSession::new(idx);
                            state = ScreenState::Playing;
                            break;
                        }
                    }
                }

                draw_centered_text(
                    &vp,
                    &format!("FPS: {}  |  Cham vao map de bat dau", get_fps()),
                    640.0,
                    672.0,
                    22.0,
                    Color::from_rgba(140, 230, 160, 255),
                );
            }

            ScreenState::Playing => {
                let cfg = DIFFICULTIES[session.diff_idx];
                let now = get_time() - session.start_time;
                let dt = get_frame_time() as f64;

                // Nút quay lại Menu ở góc trên trái
                let back_rect = (24.0, 20.0, 125.0, 46.0);
                let mut exit_to_menu = false;

                // Ghi nhận hiệu ứng sóng chạm (Touch Ripple)
                for &(_, pos) in &taps {
                    if point_in_rect(pos, back_rect.0, back_rect.1, back_rect.2, back_rect.3) {
                        exit_to_menu = true;
                        break;
                    }
                    session.ripples.push(TouchRipple {
                        x: pos.x,
                        y: pos.y,
                        color: cfg.accent,
                        spawn_time: now,
                    });
                }

                if exit_to_menu || is_key_pressed(KeyCode::Escape) {
                    state = ScreenState::Menu;
                } else {
                    // 1. Xử lý tap vào nốt đầu tiên chưa hoàn thành
                    for &(touch_id, tap_pos) in &taps {
                        if let Some(idx) = session.notes.iter().position(|n| {
                            !n.resolved
                                && match n.kind {
                                    HitKind::Circle => true,
                                    HitKind::Slider { started, .. } => !started,
                                }
                        }) {
                            let note_time = session.notes[idx].time;
                            let note_x = session.notes[idx].x;
                            let note_y = session.notes[idx].y;
                            let diff = (now - note_time).abs();
                            let dist = ((tap_pos.x - note_x).powi(2) + (tap_pos.y - note_y).powi(2)).sqrt();

                            if diff <= HIT_WINDOW_50 && dist <= cfg.circle_radius * 1.18 {
                                match &mut session.notes[idx].kind {
                                    HitKind::Circle => {
                                        session.notes[idx].resolved = true;
                                        let (pts, label, col) = if diff <= HIT_WINDOW_300 {
                                            (300, "300", SKYBLUE)
                                        } else if diff <= HIT_WINDOW_100 {
                                            (100, "100", GREEN)
                                        } else {
                                            (50, "50", YELLOW)
                                        };
                                        session.register_hit(note_x, note_y, pts, label, col, now);
                                    }
                                    HitKind::Slider {
                                        started,
                                        tracking_touch_id,
                                        ..
                                    } => {
                                        *started = true;
                                        *tracking_touch_id = touch_id;
                                    }
                                }
                            }
                        }
                    }

                    // 2. Cập nhật Miss và theo dõi Slider đang kéo
                    let mut pending_hits: Vec<(f32, f32, u64, &'static str, Color)> = Vec::new();
                    for note in &mut session.notes {
                        if note.resolved {
                            continue;
                        }
                        match &mut note.kind {
                            HitKind::Circle => {
                                if now - note.time > HIT_WINDOW_50 {
                                    note.resolved = true;
                                    pending_hits.push((note.x, note.y, 0, "MISS", RED));
                                }
                            }
                            HitKind::Slider {
                                end_x,
                                end_y,
                                duration,
                                started,
                                tracking_touch_id,
                                tracked_time,
                            } => {
                                if !*started && now - note.time > HIT_WINDOW_50 {
                                    note.resolved = true;
                                    pending_hits.push((note.x, note.y, 0, "MISS", RED));
                                } else if *started {
                                    let progress = ((now - note.time) / *duration).clamp(0.0, 1.0) as f32;
                                    let bx = note.x + (*end_x - note.x) * progress;
                                    let by = note.y + (*end_y - note.y) * progress;

                                    if let Some(p) = active_pointer_pos(&vp, *tracking_touch_id) {
                                        let d = ((p.x - bx).powi(2) + (p.y - by).powi(2)).sqrt();
                                        if d <= cfg.circle_radius * 2.1 {
                                            *tracked_time += dt;
                                        }
                                    }

                                    if now >= note.time + *duration {
                                        note.resolved = true;
                                        let ratio = (*tracked_time / *duration).clamp(0.0, 1.0);
                                        if ratio >= 0.72 {
                                            pending_hits.push((*end_x, *end_y, 300, "300", SKYBLUE));
                                        } else if ratio >= 0.40 {
                                            pending_hits.push((*end_x, *end_y, 100, "100", GREEN));
                                        } else if ratio >= 0.18 {
                                            pending_hits.push((*end_x, *end_y, 50, "50", YELLOW));
                                        } else {
                                            pending_hits.push((*end_x, *end_y, 0, "MISS", RED));
                                        }
                                    }
                                }
                            }
                        }
                    }

                    for (x, y, pts, label, col) in pending_hits {
                        session.register_hit(x, y, pts, label, col, now);
                    }

                    // 3. Lọc các nốt đang hiển thị trên màn hình
                    let visible: Vec<&HitObject> = session
                        .notes
                        .iter()
                        .filter(|n| {
                            !n.resolved
                                && n.time - now <= cfg.approach_time
                                && match n.kind {
                                    HitKind::Circle => now - n.time <= HIT_WINDOW_50,
                                    HitKind::Slider { duration, .. } => now <= n.time + duration + 0.05,
                                }
                        })
                        .collect();

                    // Vẽ đường dẫn (Follow Points)
                    for pair in visible.windows(2) {
                        let p1 = vp.to_screen(pair[0].x, pair[0].y);
                        let p2 = vp.to_screen(pair[1].x, pair[1].y);
                        draw_line(
                            p1.x,
                            p1.y,
                            p2.x,
                            p2.y,
                            2.5 * vp.scale,
                            Color::from_rgba(255, 255, 255, 42),
                        );
                    }

                    // Vẽ nốt từ sau ra trước để nốt cần bấm trước luôn nằm trên cùng
                    for note in visible.iter().rev() {
                        let base_col = COMBO_COLORS[note.color_idx];
                        let time_left = note.time - now;
                        let fade_in = (1.0 - (time_left / cfg.approach_time).clamp(0.0, 1.0) * 0.65) as f32;
                        let mut fill_col = base_col;
                        fill_col.a = 0.85 * fade_in;

                        let r = cfg.circle_radius * vp.scale;
                        let p_start = vp.to_screen(note.x, note.y);

                        // Nếu là Slider: vẽ thân đường kéo + bóng kéo
                        if let HitKind::Slider {
                            end_x,
                            end_y,
                            duration,
                            started,
                            ..
                        } = note.kind
                        {
                            let p_end = vp.to_screen(end_x, end_y);
                            let mut border_c = WHITE;
                            border_c.a = 0.75 * fade_in;
                            let mut track_c = base_col;
                            track_c.a = 0.32 * fade_in;

                            // Thân Slider ngoài (viền trắng) và trong (màu combo)
                            draw_line(p_start.x, p_start.y, p_end.x, p_end.y, r * 2.0, border_c);
                            draw_circle(p_end.x, p_end.y, r, border_c);
                            draw_line(p_start.x, p_start.y, p_end.x, p_end.y, r * 1.82, Color::from_rgba(22, 24, 36, 235));
                            draw_circle(p_end.x, p_end.y, r * 0.91, Color::from_rgba(22, 24, 36, 235));
                            draw_line(p_start.x, p_start.y, p_end.x, p_end.y, r * 1.75, track_c);
                            draw_circle(p_end.x, p_end.y, r * 0.88, track_c);

                            // Bóng Slider di chuyển khi đang kéo
                            if started || now >= note.time {
                                let prog = ((now - note.time) / duration).clamp(0.0, 1.0) as f32;
                                let ball = vp.to_screen(
                                    note.x + (end_x - note.x) * prog,
                                    note.y + (end_y - note.y) * prog,
                                );
                                draw_circle(ball.x, ball.y, r * 0.88, WHITE);
                                draw_circle(ball.x, ball.y, r * 0.65, base_col);
                                draw_circle_lines(
                                    ball.x,
                                    ball.y,
                                    r * 1.45,
                                    3.0 * vp.scale,
                                    Color::from_rgba(255, 255, 255, 160),
                                );
                            }
                        }

                        // Đầu nốt tròn (Hit Circle)
                        let show_head = match note.kind {
                            HitKind::Circle => true,
                            HitKind::Slider { started, .. } => !started,
                        };

                        if show_head {
                            draw_circle(p_start.x, p_start.y, r, fill_col);
                            draw_circle_lines(p_start.x, p_start.y, r, 4.0 * vp.scale, WHITE);
                            draw_centered_text(
                                &vp,
                                &note.number.to_string(),
                                note.x,
                                note.y,
                                34.0,
                                WHITE,
                            );

                            if time_left > 0.0 {
                                let progress = (time_left / cfg.approach_time).clamp(0.0, 1.0) as f32;
                                let approach_r = r + r * 2.1 * progress;
                                let mut app_col = base_col;
                                app_col.a = 0.85;
                                draw_circle_lines(
                                    p_start.x,
                                    p_start.y,
                                    approach_r,
                                    3.2 * vp.scale,
                                    app_col,
                                );
                            }
                        }
                    }

                    // 4. Hiệu ứng sóng chạm (Touch Ripples)
                    session.ripples.retain(|rp| now - rp.spawn_time < 0.28);
                    for rp in &session.ripples {
                        let p = ((now - rp.spawn_time) / 0.28) as f32;
                        let pos = vp.to_screen(rp.x, rp.y);
                        let mut c = rp.color;
                        c.a = (1.0 - p) * 0.75;
                        draw_circle_lines(
                            pos.x,
                            pos.y,
                            (16.0 + p * 52.0) * vp.scale,
                            3.0 * vp.scale,
                            c,
                        );
                    }

                    // 5. Hiệu ứng chữ 300 / 100 / 50 / MISS
                    session.feedbacks.retain(|f| now - f.spawn_time < 0.45);
                    for fb in &session.feedbacks {
                        let p = ((now - fb.spawn_time) / 0.45) as f32;
                        let mut c = fb.color;
                        c.a = 1.0 - p;
                        draw_centered_text(&vp, fb.text, fb.x, fb.y - p * 26.0, 28.0, c);
                    }

                    // 6. Thanh HUD (HP, Điểm, Accuracy, Combo, FPS, Nút Menu)
                    let bp = vp.to_screen(back_rect.0, back_rect.1);
                    draw_rectangle(
                        bp.x,
                        bp.y,
                        back_rect.2 * vp.scale,
                        back_rect.3 * vp.scale,
                        Color::from_rgba(35, 40, 58, 220),
                    );
                    draw_rectangle_lines(
                        bp.x,
                        bp.y,
                        back_rect.2 * vp.scale,
                        back_rect.3 * vp.scale,
                        2.0 * vp.scale,
                        Color::from_rgba(140, 155, 190, 200),
                    );
                    draw_centered_text(
                        &vp,
                        "< MENU",
                        back_rect.0 + back_rect.2 * 0.5,
                        back_rect.1 + back_rect.3 * 0.5,
                        20.0,
                        WHITE,
                    );

                    // Thanh máu (HP bar)
                    let hp_pos = vp.to_screen(175.0, 32.0);
                    draw_rectangle(
                        hp_pos.x,
                        hp_pos.y,
                        360.0 * vp.scale,
                        18.0 * vp.scale,
                        Color::from_rgba(40, 44, 62, 220),
                    );
                    draw_rectangle(
                        hp_pos.x,
                        hp_pos.y,
                        360.0 * session.hp * vp.scale,
                        18.0 * vp.scale,
                        cfg.accent,
                    );

                    // Điểm & Accuracy góc trên phải
                    draw_centered_text(
                        &vp,
                        &format!("{:08}", session.score),
                        1140.0,
                        38.0,
                        38.0,
                        WHITE,
                    );
                    draw_centered_text(
                        &vp,
                        &format!("{:.2}%", session.accuracy()),
                        1160.0,
                        78.0,
                        26.0,
                        Color::from_rgba(190, 220, 255, 255),
                    );

                    // Combo góc dưới trái & FPS góc dưới phải
                    draw_centered_text(&vp, &format!("{}x", session.combo), 95.0, 675.0, 52.0, SKYBLUE);
                    draw_centered_text(
                        &vp,
                        &format!("FPS: {}", get_fps()),
                        1185.0,
                        688.0,
                        22.0,
                        GREEN,
                    );

                    // Chuyển sang màn hình kết quả khi xong toàn bộ nốt
                    if session.notes.iter().all(|n| n.resolved) {
                        state = ScreenState::Result;
                    }
                }
            }

            ScreenState::Result => {
                let cfg = DIFFICULTIES[session.diff_idx];
                let (grade, grade_col) = session.grade();

                draw_centered_text(&vp, cfg.name, 640.0, 90.0, 44.0, WHITE);
                draw_centered_text(&vp, grade, 310.0, 330.0, 180.0, grade_col);

                draw_centered_text(
                    &vp,
                    &format!("SCORE: {:08}", session.score),
                    820.0,
                    210.0,
                    38.0,
                    WHITE,
                );
                draw_centered_text(
                    &vp,
                    &format!("ACCURACY: {:.2}%", session.accuracy()),
                    820.0,
                    265.0,
                    30.0,
                    SKYBLUE,
                );
                draw_centered_text(
                    &vp,
                    &format!("MAX COMBO: {}x", session.max_combo),
                    820.0,
                    315.0,
                    30.0,
                    YELLOW,
                );
                draw_centered_text(
                    &vp,
                    &format!(
                        "300: {}   |   100: {}   |   50: {}   |   MISS: {}",
                        session.count_300, session.count_100, session.count_50, session.count_miss
                    ),
                    820.0,
                    375.0,
                    24.0,
                    Color::from_rgba(210, 215, 230, 255),
                );

                // Hai nút cảm ứng lớn: RETRY & MENU
                let retry_btn = (310.0, 515.0, 280.0, 82.0);
                let menu_btn = (690.0, 515.0, 280.0, 82.0);

                for &(bx, by, bw, bh, label, col) in &[
                    (retry_btn.0, retry_btn.1, retry_btn.2, retry_btn.3, "CHOI LAI", cfg.accent),
                    (menu_btn.0, menu_btn.1, menu_btn.2, menu_btn.3, "CHON MAP", Color::new(0.45, 0.55, 0.85, 1.0)),
                ] {
                    let p = vp.to_screen(bx, by);
                    draw_rectangle(p.x, p.y, bw * vp.scale, bh * vp.scale, Color::from_rgba(30, 35, 52, 255));
                    draw_rectangle_lines(p.x, p.y, bw * vp.scale, bh * vp.scale, 3.0 * vp.scale, col);
                    draw_centered_text(&vp, label, bx + bw * 0.5, by + bh * 0.5, 30.0, WHITE);
                }

                for &(_, pos) in &taps {
                    if point_in_rect(pos, retry_btn.0, retry_btn.1, retry_btn.2, retry_btn.3) {
                        session = GameSession::new(session.diff_idx);
                        state = ScreenState::Playing;
                        break;
                    } else if point_in_rect(pos, menu_btn.0, menu_btn.1, menu_btn.2, menu_btn.3) {
                        state = ScreenState::Menu;
                        break;
                    }
                }
            }
        }

        next_frame().await;
    }
}
