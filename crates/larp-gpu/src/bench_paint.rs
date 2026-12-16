//! TEST BUILD ONLY, never in a pull request: paints streamed textures by
//! itself, so a benchmark that runs without mods (GTAVI-Bench) can measure
//! live overrides. Off unless `LARP_TEXTURE_BENCH` or `JAXE_TEXTURE_BENCH`
//! holds a count: from then on, every 2 s, textures of 128 to 512 texels on
//! the card that no override paints yet get one (a plain magenta image)
//! through the same calls a mod makes, until that many ids are painted.

use std::time::Duration;

const MIN: u32 = 128;
const MAX: u32 = 512;
const EVERY: Duration = Duration::from_secs(2);

pub fn start() {
    let Some(most) = ["LARP_TEXTURE_BENCH", "JAXE_TEXTURE_BENCH"]
        .iter()
        .find_map(|k| std::env::var(k).ok())
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|&n| n > 0)
    else {
        return;
    };
    tracing::info!("texture bench: painting up to {most} textures ({MIN}-{MAX} texels)");
    let _ = std::thread::Builder::new()
        .name("texture-bench".into())
        .spawn(move || {
            let rgba = [255u8, 0, 255, 255].repeat(16);
            let mut painted = 0usize;
            while painted < most {
                std::thread::sleep(EVERY);
                let ids: Vec<(u32, u32)> = crate::texture_override::texture_list(MIN, MAX)
                    .into_iter()
                    .filter(|l| !l.overridden)
                    .map(|l| (l.path, l.index))
                    .take(most - painted)
                    .collect();
                if ids.is_empty() {
                    continue;
                }
                crate::texture_override::texture_override(&ids, &rgba, 4, 4);
                painted += ids.len();
                tracing::info!("texture bench: {painted} of {most} painted");
            }
        });
}
