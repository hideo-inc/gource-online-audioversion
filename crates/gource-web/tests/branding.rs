// SPDX-License-Identifier: GPL-3.0-or-later

//! A recording's watermark and cards (`record-branding`,
//! `record-title-card`, `record-history`), through the record driver.

mod common;

use common::*;
use gource_core::settings::Settings;
use gource_core::view::{BrandView, SceneView};
use gource_web::record::planner::RecordPlanner;
use gource_web::record::stop::LAST;

/// Ten years, two people, a bot and an AI agent as author.
const LOG: &[u8] = b"\
1400000000|Ada|A|/src/main.rs
1430000000|Grace|A|/src/lib.rs
1460000000|dependabot[bot]|M|/Cargo.lock
1500000000|Ada|M|/src/main.rs
1560000000|Grace|M|/src/lib.rs
1600000000|Claude|M|/src/lib.rs||ai=au:claude
1716000000|Ada|M|/README.md
";

fn lines(view: &SceneView, b: &BrandView) -> Vec<String> {
    b.card
        .iter()
        .map(|l| l.map(|l| view.str(l).to_string()).unwrap_or_default())
        .collect()
}

type Frames = Vec<(Option<BrandView>, Vec<String>)>;

/// The dry run's frame count.
fn exact_frames(pairs: &[(&str, &str)]) -> u64 {
    let log = parse_log(LOG);
    let mut planner = RecordPlanner::create(
        &log,
        Settings::default(),
        LIVE,
        &request(pairs),
        TestClock::default(),
    )
    .unwrap();
    while planner.run_for(8.0) > 0 {}
    assert!(planner.done());
    planner.frames()
}

/// Every frame's brand view and card lines, with the dry run's count when
/// `exact`, and the simulation's tick count after each frame.
fn run_with(pairs: &[(&str, &str)], exact: bool) -> (Frames, Vec<u64>) {
    let log = parse_log(LOG);
    let mut d = driver(&log, pairs).unwrap();
    if exact {
        d.set_exact_frames(exact_frames(pairs));
    }
    d.begin_recording();
    while !d.prepare_for(8.0) {}
    let (mut out, mut ticks) = (Vec::new(), Vec::new());
    for _ in 0..20_000 {
        let flags = d.step_frame().unwrap();
        let view = d.engine().scene_view();
        let brand = view.hud.brand;
        out.push((brand, brand.map(|b| lines(view, &b)).unwrap_or_default()));
        ticks.push(d.engine().status().ticks);
        if flags & LAST != 0 {
            return (out, ticks);
        }
    }
    panic!("the run did not end");
}

fn run(pairs: &[(&str, &str)]) -> Frames {
    run_with(pairs, false).0
}

fn with(
    pairs: &[(&'static str, &'static str)],
    more: &[(&'static str, &'static str)],
) -> Vec<(&'static str, &'static str)> {
    pairs
        .iter()
        .copied()
        .filter(|(k, _)| !more.iter().any(|(m, _)| m == k))
        .chain(more.iter().copied())
        .collect()
}

/// Frames that show the end card.
fn end_card_frames(frames: &Frames) -> Vec<usize> {
    frames
        .iter()
        .enumerate()
        .filter(|(_, (b, t))| b.unwrap().card_alpha > 0.0 && t[2] == "made with gource.online")
        .map(|(i, _)| i)
        .collect()
}

const ON: &[(&str, &str)] = &[
    ("record-branding", "on"),
    ("record-title-card", "on"),
    ("record-framerate", "30"),
    ("seconds-per-day", "0.001"),
    ("record-card-name", "owner/repo"),
];

#[test]
fn branding_and_cards_are_on_by_default() {
    let req = gource_web::record::setup::RecordRequest::default();
    assert!(req.options.branding && req.options.title_card && !req.options.partial_history);
}

#[test]
fn the_title_card_opens_and_the_end_card_closes_the_video() {
    let (frames, _) = run_with(ON, true);
    let seconds = (frames.len() as f64 / 30.0).round() as u64;
    // Every frame has the watermark.
    assert!(frames.iter().all(|(b, _)| b.is_some_and(|b| b.watermark)));

    let (first, text) = &frames[0];
    assert_eq!(first.unwrap().card_alpha, 1.0);
    // The exact length is stated.
    assert_eq!(
        text[0],
        format!("owner/repo: 10 years in {seconds} seconds"),
        "{} frames",
        frames.len()
    );
    // Gone after one second.
    assert_eq!(frames[30].0.unwrap().card_alpha, 0.0);

    let (last, text) = frames.last().unwrap();
    assert_eq!(last.unwrap().card_alpha, 1.0);
    // Ada and Grace: no bot, no agent.
    assert_eq!(
        text,
        &[
            "owner/repo",
            "2014\u{2013}2024 \u{b7} 2 contributors",
            "made with gource.online"
        ]
    );
    // The end card covers the last three seconds and fades in.
    let shown = end_card_frames(&frames).len();
    assert!((88..=91).contains(&shown), "{shown}");
    let mid = &frames[frames.len() / 2].0.unwrap();
    assert_eq!(mid.card_alpha, 0.0);
}

#[test]
fn a_length_not_measured_is_not_stated() {
    let frames = run(ON);
    assert_eq!(frames[0].1[0], "owner/repo: 10 years");
    // A loop runs to its limit: that length is known.
    let looped = with(ON, &[("loop", "true"), ("record-max-seconds", "12")]);
    assert_eq!(run(&looped)[0].1[0], "owner/repo: 10 years in 12 seconds");
}

#[test]
fn the_title_card_holds_the_history_while_it_is_opaque() {
    let (frames, ticks) = run_with(ON, false);
    // 1 s less the 0.3 s fade at 30 fps: 21 frames without a tick.
    let held = ticks.iter().take_while(|&&t| t == 0).count();
    assert_eq!(held, 21, "{:?}", &ticks[..32]);
    assert_eq!(frames[20].0.unwrap().card_alpha, 1.0);
    assert!(frames[21].0.unwrap().card_alpha < 1.0);
    // Then the run as without a title card, 21 frames later.
    let (plain, plain_ticks) = run_with(&with(ON, &[("record-title-card", "off")]), false);
    assert_eq!(frames.len(), plain.len() + 21);
    assert_eq!(&ticks[21..], &plain_ticks[..]);
    // The dry run and the estimate count the hold too.
    assert_eq!(exact_frames(ON), frames.len() as u64);
    let log = parse_log(LOG);
    let d = driver(&log, ON).unwrap();
    assert!(d.setup().estimate.upper_s * 30.0 >= frames.len() as f64);
    assert_eq!(d.setup().title_hold_frames, 21);
    let off = driver(&log, &with(ON, &[("record-title-card", "off")])).unwrap();
    assert!((d.setup().estimate.about_s - off.setup().estimate.about_s - 0.7).abs() < 1e-9);
    // A length fit leaves the hold out of the history's time.
    let fit = |pairs: &[(&str, &str)]| {
        driver(&log, pairs)
            .unwrap()
            .setup()
            .seconds_per_day_for(&log, 15.0)
            .unwrap()
    };
    assert!(fit(ON) < fit(&with(ON, &[("record-title-card", "off")])));
}

#[test]
fn until_every_user_has_left_the_end_card_closes_the_run() {
    let until = with(ON, &[("record-tail-seconds", "-1")]);
    // Measured: the last three seconds.
    let (frames, _) = run_with(&until, true);
    let shown = end_card_frames(&frames);
    assert!((88..=91).contains(&shown.len()), "{}", shown.len());
    assert_eq!(*shown.last().unwrap(), frames.len() - 1);
    // Not measured: from 3 s before the least the tail lasts to the end,
    // not from the second after the last commit.
    let frames = run(&until);
    let shown = end_card_frames(&frames);
    assert_eq!(*shown.last().unwrap(), frames.len() - 1);
    assert!(
        (88..=180).contains(&shown.len()),
        "{} of {} frames",
        shown.len(),
        frames.len()
    );
}

#[test]
fn short_limits_leave_half_the_video_to_the_history() {
    let short = with(ON, &[("record-max-seconds", "2")]);
    let frames = run(&short);
    assert_eq!(frames.len(), 60);
    let shown = end_card_frames(&frames);
    assert_eq!(shown.first(), Some(&30), "the second half");
    let title = frames
        .iter()
        .filter(|(b, t)| b.unwrap().card_alpha > 0.0 && t[2].is_empty())
        .count();
    assert!(title <= 30, "{title}");
}

#[test]
fn a_tail_of_zero_has_no_end_card() {
    let frames = run(&with(ON, &[("record-tail-seconds", "0")]));
    assert!(end_card_frames(&frames).is_empty());
}

#[test]
fn a_partial_history_states_no_years_or_contributors() {
    let pairs: Vec<_> = ON
        .iter()
        .copied()
        .chain([("record-history", "partial")])
        .collect();
    let frames = run(&pairs);
    assert_eq!(frames[0].1[0], "owner/repo");
    assert_eq!(
        frames.last().unwrap().1,
        ["owner/repo", "", "made with gource.online"]
    );
}

#[test]
fn a_log_with_no_name_skips_the_name_line() {
    // The title (`title`) does not name the cards.
    let pairs = with(ON, &[("record-card-name", ""), ("title", "owner/repo")]);
    let frames = run(&pairs);
    assert_eq!(frames[0].1[0], "10 years");
    assert_eq!(
        frames.last().unwrap().1,
        [
            "",
            "2014\u{2013}2024 \u{b7} 2 contributors",
            "made with gource.online"
        ]
    );
}

#[test]
fn branding_off_leaves_the_frames_unbranded() {
    let off: Vec<_> = ON
        .iter()
        .map(|&(k, v)| {
            if k.starts_with("record-branding") || k == "record-title-card" {
                (k, "off")
            } else {
                (k, v)
            }
        })
        .collect();
    assert!(run(&off).iter().all(|(b, _)| b.is_none()));
    // Branding without the title card: the watermark and the end card.
    let no_title: Vec<_> = ON
        .iter()
        .map(|&(k, v)| {
            if k == "record-title-card" {
                (k, "off")
            } else {
                (k, v)
            }
        })
        .collect();
    let frames = run(&no_title);
    assert_eq!(frames[0].0.unwrap().card_alpha, 0.0);
    assert!(frames[0].0.unwrap().watermark);
    assert_eq!(frames.last().unwrap().1[2], "made with gource.online");
}

#[test]
fn the_overlay_draws_text_and_a_card_quad() {
    let log = parse_log(LOG);
    // The last frame, with and without the end card (no title card, so
    // both runs tick alike).
    let draw = |branding: &'static str| {
        let pairs = with(
            ON,
            &[("record-title-card", "off"), ("record-branding", branding)],
        );
        let mut d = driver(&log, &pairs).unwrap();
        d.begin_recording();
        while !d.prepare_for(8.0) {}
        while d.step_frame().unwrap() & LAST == 0 {}
        let f = d.engine().frame_data();
        (f.text.len(), f.quads.len(), f.commands.len())
    };
    let off = draw("off");
    let on = draw("on");
    assert!(on.0 > off.0, "text {on:?} {off:?}");
    assert!(on.1 > off.1, "the card's background quad {on:?} {off:?}");
    // Adjacent text commands merge; the card quad between them does not.
    assert!(
        on.2 >= off.2 + 2,
        "card quad and card text commands {on:?} {off:?}"
    );
}

#[test]
fn previews_show_the_watermark_without_cards() {
    let log = parse_log(LOG);
    let mut d = driver(&log, ON).unwrap();
    while !d.preview_for(0.0, 1e9).unwrap() {}
    let b = d.engine().scene_view().hud.brand.unwrap();
    assert!(b.watermark);
    assert_eq!(b.card_alpha, 0.0);
}
