use dioxus::desktop::tao::window::Icon;
use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
use gamesweep_lib::app::App;

fn build_app_icon() -> Icon {
    let width = 32u32;
    let height = 32u32;
    let mut rgba = vec![0u8; (width * height * 4) as usize];

    for y in 0..height {
        for x in 0..width {
            // Rounded-square background with radius 7px
            let cx = if x < 7 {
                7i32
            } else if x >= 25 {
                24i32
            } else {
                x as i32
            };
            let cy = if y < 7 {
                7i32
            } else if y >= 25 {
                24i32
            } else {
                y as i32
            };
            let dx = x as i32 - cx;
            let dy = y as i32 - cy;
            if dx * dx + dy * dy > 49 {
                continue;
            }

            let is_bar = (8..11).contains(&y) && (7..25).contains(&x)
                || (14..17).contains(&y) && (11..25).contains(&x)
                || (20..23).contains(&y) && (7..20).contains(&x);

            let (r, g, b) = if is_bar {
                if (14..17).contains(&y) {
                    (16, 185, 129) // emerald accent
                } else {
                    (250, 250, 250) // crisp zinc white
                }
            } else {
                (24, 24, 27) // dark zinc card
            };

            let idx = ((y * width + x) * 4) as usize;
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = 255;
        }
    }

    Icon::from_rgba(rgba, width, height).expect("32x32 RGBA buffer matches icon dimensions")
}

fn main() {
    let icon = build_app_icon();
    dioxus::LaunchBuilder::desktop()
        .with_cfg(
            Config::new()
                .with_icon(icon.clone())
                .with_window(
                    WindowBuilder::new()
                        .with_title("GameSweep")
                        .with_inner_size(LogicalSize::new(1340.0, 860.0))
                        .with_min_inner_size(LogicalSize::new(1024.0, 680.0))
                        .with_window_icon(Some(icon)),
                ),
        )
        .launch(App);
}
