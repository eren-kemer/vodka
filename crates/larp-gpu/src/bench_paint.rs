//! TEST BUILD ONLY, never in a pull request: paints streamed textures by
//! itself, so a benchmark that runs without mods (GTAVI-Bench) can measure
//! live overrides. Off unless `LARP_TEXTURE_BENCH` or `JAXE_TEXTURE_BENCH`
//! holds a count: from then on, every 2 s, textures of 128 to 512 texels on
//! the card that no override paints yet get one (a plain magenta image)
//! through the same calls a mod makes, until that many ids are painted.
//! With `LARP_TEXTURE_BENCH_CLEAR=<seconds>` (or `JAXE_...`), every override
//! is cleared that long after the first paint, as a mod's clear would, and
//! the counts are logged (a check that clear gives the title's texels back).
//! With `LARP_TEXTURE_BENCH_DISTINCT=1` (or `JAXE_...`), every texture gets
//! its own 1024x512 picture (one override call each) instead of one shared
//! 4x4 image, to measure what many different pictures cost in RAM.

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
    let clear_after = ["LARP_TEXTURE_BENCH_CLEAR", "JAXE_TEXTURE_BENCH_CLEAR"]
        .iter()
        .find_map(|k| std::env::var(k).ok())
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map(Duration::from_secs);
    let distinct = ["LARP_TEXTURE_BENCH_DISTINCT", "JAXE_TEXTURE_BENCH_DISTINCT"]
        .iter()
        .any(|k| std::env::var(k).is_ok_and(|v| v.trim() == "1"));
    tracing::info!(
        "texture bench: painting up to {most} textures ({MIN}-{MAX} texels), distinct pictures: {distinct}"
    );
    let _ = std::thread::Builder::new()
        .name("texture-bench".into())
        .spawn(move || {
            let rgba = [255u8, 0, 255, 255].repeat(16);
            let mut painted = 0usize;
            let mut all: Vec<(u32, u32)> = Vec::new();
            let mut first: Option<std::time::Instant> = None;
            loop {
                std::thread::sleep(EVERY);
                if let (Some(after), Some(t)) = (clear_after, first) {
                    if t.elapsed() >= after {
                        let on_card = crate::texture_override::texture_list(0, u32::MAX)
                            .iter()
                            .filter(|l| l.overridden)
                            .count();
                        let had = crate::texture_override::texture_clear(&all);
                        let left = crate::texture_override::texture_list(0, u32::MAX)
                            .iter()
                            .filter(|l| l.overridden)
                            .count();
                        tracing::info!(
                            "texture bench: cleared {had} of {} overrides ({on_card} painted on the card before, {left} after)",
                            all.len()
                        );
                        return;
                    }
                }
                if painted >= most {
                    if clear_after.is_none() {
                        return;
                    }
                    continue;
                }
                let ids: Vec<(u32, u32)> = crate::texture_override::texture_list(MIN, MAX)
                    .into_iter()
                    .filter(|l| !l.overridden)
                    .map(|l| (l.path, l.index))
                    .take(most - painted)
                    .collect();
                if ids.is_empty() {
                    continue;
                }
                if distinct {
                    for (n, id) in ids.iter().enumerate() {
                        let shade = ((painted + n) % 256) as u8;
                        let picture = [shade, 255 - shade, 128, 255].repeat(1024 * 512);
                        crate::texture_override::texture_override(&[*id], &picture, 1024, 512);
                    }
                } else {
                    crate::texture_override::texture_override(&ids, &rgba, 4, 4);
                }
                first.get_or_insert_with(std::time::Instant::now);
                painted += ids.len();
                all.extend_from_slice(&ids);
                tracing::info!("texture bench: {painted} of {most} painted");
            }
        });
}
