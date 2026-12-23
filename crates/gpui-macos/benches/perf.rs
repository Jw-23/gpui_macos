//! Zero-dependency performance benchmarks for `gpui-macos`.
//!
//! Run with:
//! ```bash
//! cargo bench -p gpui-macos
//! ```

use std::hint::black_box;
use std::time::{Duration, Instant};

use gpui::{Hsla, SpringState, px};
use gpui_macos::core::{
    MacDate, PresenceTracker, TransitionKind, day_of_week, days_in_month, lerp_hsla,
    transition_metrics,
};
use gpui_macos::symbols::{SfSymbol, fallback_svg, fallback_svg_body};
use gpui_macos::theme::{
    AccentColor, ControlSize, GlassMode, MacTheme, ThemeColors, ThemeMotion, ThemePreset,
};
use gpui_macos::widgets::{
    ButtonShape, ToastQueue, ToastVariant, button_geometry, clamp_step, spinner_svg_markup,
    toggle_travel,
};

struct BenchResult {
    name: &'static str,
    iters_per_sample: usize,
    mean_ns: f64,
    min_ns: f64,
    median_ns: f64,
    p95_ns: f64,
}

fn bench<F: FnMut()>(name: &'static str, warmup: usize, samples: usize, iters: usize, mut f: F) -> BenchResult {
    for _ in 0..warmup {
        f();
    }

    let mut timings = Vec::with_capacity(samples);
    for _ in 0..samples {
        let start = Instant::now();
        for _ in 0..iters {
            f();
        }
        let elapsed = start.elapsed().as_nanos() as f64 / iters as f64;
        timings.push(elapsed);
    }

    timings.sort_by(|a, b| a.total_cmp(b));
    let mean_ns = timings.iter().sum::<f64>() / timings.len() as f64;
    let min_ns = timings[0];
    let median_ns = timings[timings.len() / 2];
    let p95_idx = ((timings.len() as f64 * 0.95).ceil() as usize)
        .saturating_sub(1)
        .min(timings.len() - 1);
    let p95_ns = timings[p95_idx];

    BenchResult {
        name,
        iters_per_sample: iters,
        mean_ns,
        min_ns,
        median_ns,
        p95_ns,
    }
}

fn format_duration_ns(ns: f64) -> String {
    if ns >= 1_000.0 {
        format!("{:>7.2} µs", ns / 1_000.0)
    } else {
        format!("{:>7.2} ns", ns)
    }
}

fn format_throughput(mean_ns: f64) -> String {
    if mean_ns <= 0.0 {
        return "      ∞".to_owned();
    }
    let ops_per_sec = 1_000_000_000.0 / mean_ns;
    if ops_per_sec >= 1_000_000.0 {
        format!("{:>6.2} M/s", ops_per_sec / 1_000_000.0)
    } else if ops_per_sec >= 1_000.0 {
        format!("{:>6.2} K/s", ops_per_sec / 1_000.0)
    } else {
        format!("{:>6.1}  /s", ops_per_sec)
    }
}

fn print_results(results: &[BenchResult]) {
    println!(
        "{:<34} {:>10} {:>11} {:>11} {:>11} {:>11} {:>11}",
        "benchmark", "iters", "mean", "min", "median", "p95", "throughput"
    );
    println!("{}", "-".repeat(105));
    for r in results {
        println!(
            "{:<34} {:>10} {:>11} {:>11} {:>11} {:>11} {:>11}",
            r.name,
            r.iters_per_sample,
            format_duration_ns(r.mean_ns),
            format_duration_ns(r.min_ns),
            format_duration_ns(r.median_ns),
            format_duration_ns(r.p95_ns),
            format_throughput(r.mean_ns),
        );
    }
}

fn main() {
    let quick = std::env::args().any(|a| a == "--quick");
    let samples = if quick { 10 } else { 25 };
    let scale = if quick { 4 } else { 1 };

    let mut results = Vec::new();

    // --- Theme ---
    results.push(bench("theme/colors_light", 100, samples, 20_000 / scale, || {
        black_box(ThemeColors::light(
            black_box(AccentColor::Blue),
            black_box(true),
        ));
    }));
    results.push(bench("theme/colors_dark", 100, samples, 20_000 / scale, || {
        black_box(ThemeColors::dark(
            black_box(AccentColor::Purple),
            black_box(true),
        ));
    }));
    results.push(bench("theme/mac_theme_new", 100, samples, 10_000 / scale, || {
        black_box(MacTheme::new(
            black_box(ThemePreset::Tahoe),
            black_box(false),
            black_box(AccentColor::Blue),
            black_box(GlassMode::Tinted),
        ));
    }));
    let mut theme = MacTheme::default();
    let mut dark = false;
    results.push(bench("theme/mac_theme_toggle_dark", 100, samples, 10_000 / scale, || {
        dark = !dark;
        theme.set_dark(black_box(dark));
        black_box(&theme.colors);
    }));
    let mut accent_idx = 0usize;
    results.push(bench("theme/accent_hover_active", 100, samples, 50_000 / scale, || {
        let a = AccentColor::ALL[accent_idx % AccentColor::ALL.len()];
        accent_idx = accent_idx.wrapping_add(1);
        black_box(a.hover(false));
        black_box(a.active(true));
    }));

    // --- Motion & Animation ---
    let c_from = Hsla {
        h: 0.92,
        s: 0.65,
        l: 0.48,
        a: 0.4,
    };
    let c_to = Hsla {
        h: 0.08,
        s: 0.95,
        l: 0.56,
        a: 1.0,
    };
    let mut t = 0.0_f32;
    results.push(bench("motion/lerp_hsla", 500, samples, 100_000 / scale, || {
        t = (t + 0.013).fract();
        black_box(lerp_hsla(black_box(c_from), black_box(c_to), black_box(t)));
    }));
    results.push(bench("motion/transition_metrics", 500, samples, 200_000 / scale, || {
        t = (t + 0.017).fract();
        black_box(transition_metrics(
            black_box(TransitionKind::SlideUp),
            black_box(t),
            black_box(16.0),
        ));
    }));

    let enter_dur = Duration::from_millis(200);
    let exit_dur = Duration::from_millis(160);
    let base_now = Instant::now();
    let mut step_ms = 0u64;
    let mut tracker = PresenceTracker::new(true, base_now);
    results.push(bench("motion/presence_sync_step", 200, samples, 100_000 / scale, || {
        step_ms = (step_ms + 8) % 240;
        if step_ms == 0 {
            tracker = PresenceTracker::new(true, base_now);
        }
        tracker.sync(
            true,
            base_now + Duration::from_millis(step_ms),
            enter_dur,
            exit_dur,
        );
        black_box((tracker.phase(), tracker.progress()));
    }));

    let mut rev_open = true;
    let mut rev_t = base_now;
    let mut rev_tracker = PresenceTracker::new(true, base_now);
    results.push(bench("motion/presence_sync_reversal", 200, samples, 100_000 / scale, || {
        rev_open = !rev_open;
        rev_t += Duration::from_millis(16);
        rev_tracker.sync(rev_open, rev_t, enter_dur, exit_dur);
        black_box((rev_tracker.phase(), rev_tracker.progress()));
    }));

    let motion = ThemeMotion::default();
    let mut spring_state = SpringState {
        position: 0.0,
        velocity: 0.0,
    };
    let mut spring_target = 1.0_f32;
    let mut spring_tick = 0usize;
    results.push(bench("motion/spring_step_snappy", 500, samples, 100_000 / scale, || {
        spring_tick = spring_tick.wrapping_add(1);
        if spring_tick.is_multiple_of(30) {
            spring_target = 1.0 - spring_target;
        }
        spring_state = motion
            .spring_snappy
            .step(spring_state, spring_target, 1.0 / 60.0);
        black_box(spring_state.position);
    }));
    results.push(bench("motion/spring_step_gentle", 500, samples, 100_000 / scale, || {
        spring_state = motion
            .spring_gentle
            .step(spring_state, spring_target, 1.0 / 60.0);
        black_box(spring_state.position);
    }));

    // --- Calendar ---
    let date = MacDate::new(2026, 12, 23);
    results.push(bench("calendar/day_of_week", 500, samples, 200_000 / scale, || {
        black_box(day_of_week(black_box(2026), black_box(12), black_box(23)));
    }));
    results.push(bench("calendar/days_in_month", 500, samples, 200_000 / scale, || {
        black_box(days_in_month(black_box(2024), black_box(2)));
    }));
    results.push(bench("calendar/format_iso", 100, samples, 20_000 / scale, || {
        black_box(black_box(date).format_iso());
    }));
    results.push(bench("calendar/format_medium", 100, samples, 20_000 / scale, || {
        black_box(black_box(date).format_medium());
    }));

    // --- Symbols ---
    let sym_list = SfSymbol::SHOWCASE;
    let mut sym_idx = 0usize;
    results.push(bench("symbols/fallback_svg_body", 500, samples, 200_000 / scale, || {
        let sym = &sym_list[sym_idx % sym_list.len()];
        sym_idx = sym_idx.wrapping_add(1);
        black_box(fallback_svg_body(black_box(sym)));
    }));
    results.push(bench("symbols/fallback_svg_alloc", 100, samples, 20_000 / scale, || {
        let sym = &sym_list[sym_idx % sym_list.len()];
        sym_idx = sym_idx.wrapping_add(1);
        black_box(fallback_svg(black_box(sym)));
    }));
    results.push(bench("symbols/fallback_svg_data_uri", 100, samples, 10_000 / scale, || {
        let sym = &sym_list[sym_idx % sym_list.len()];
        sym_idx = sym_idx.wrapping_add(1);
        let svg = fallback_svg(black_box(sym)).replace("currentColor", "#0a84ff");
        let encoded = svg.replace('#', "%23").replace('"', "'");
        black_box(format!("data:image/svg+xml;utf8,{encoded}"));
    }));

    // --- Widgets ---
    results.push(bench("widgets/spinner_svg_markup", 100, samples, 20_000 / scale, || {
        black_box(spinner_svg_markup(
            black_box("#3a3a3c"),
            black_box("#0a84ff"),
            black_box(0.35),
        ));
    }));
    let shapes = [
        ButtonShape::RoundedRect,
        ButtonShape::Capsule,
        ButtonShape::Circle,
        ButtonShape::Square,
    ];
    let mut shape_idx = 0usize;
    results.push(bench("widgets/button_geometry", 500, samples, 200_000 / scale, || {
        let shape = shapes[shape_idx % shapes.len()];
        shape_idx = shape_idx.wrapping_add(1);
        black_box(button_geometry(
            black_box(shape),
            black_box(px(28.0)),
            black_box(px(7.0)),
            black_box(px(12.0)),
            black_box(shape_idx & 1 == 0),
        ));
    }));
    let sizes = [
        ControlSize::Mini,
        ControlSize::Small,
        ControlSize::Regular,
        ControlSize::Large,
    ];
    let mut size_idx = 0usize;
    results.push(bench("widgets/toggle_travel", 500, samples, 200_000 / scale, || {
        let size = sizes[size_idx % sizes.len()];
        size_idx = size_idx.wrapping_add(1);
        black_box(toggle_travel(black_box(size)));
    }));
    results.push(bench("widgets/clamp_step", 500, samples, 200_000 / scale, || {
        black_box(clamp_step(
            black_box(42),
            black_box(5),
            black_box(0),
            black_box(100),
        ));
    }));

    let mut q_evict = ToastQueue::new(3);
    results.push(bench("widgets/toast_queue_push_evict", 100, samples, 50_000 / scale, || {
        black_box(q_evict.push(ToastVariant::Info, "Saved", None));
    }));
    let mut q_cycle = ToastQueue::new(3);
    results.push(bench("widgets/toast_queue_push_dismiss", 100, samples, 50_000 / scale, || {
        let id = q_cycle.push(ToastVariant::Success, "Synced", Some("ok".into()));
        black_box(q_cycle.dismiss(id));
    }));

    println!(
        "\ngpui-macos performance benchmarks ({} samples/bench{})\n",
        samples,
        if quick { ", --quick" } else { "" }
    );
    print_results(&results);
    println!();
}
