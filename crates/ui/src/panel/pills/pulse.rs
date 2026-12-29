use std::f32::consts::TAU;

/// One pulse of the sound waves while the voice reads, in seconds. The outer
/// wave follows the inner one a quarter of a pulse later.
pub(crate) const PULSE: f32 = 1.0;

/// A sound wave's opacity at `time`, `delay` seconds behind the first: from
/// faint to full and back, softly.
pub(crate) fn pulse(time: f64, delay: f32) -> f32 {
    // Wraps every hour, so that the seconds stay precise as f32.
    let time = (time % 3600.0) as f32 - delay;
    0.25 + 0.75 * (0.5 - 0.5 * (TAU * time / PULSE).cos())
}
