// SPDX-License-Identifier: GPL-3.0-or-later

//! A recording's branding and cards (`record-branding`,
//! `record-title-card`): what they say and when they show.
//!
//! - The watermark, `gource.online` at the bottom right, is on every frame
//!   while `record-branding` is on (the default; anyone can turn it off).
//! - The title card covers the first second: `{name}: {N} years in {L}
//!   seconds`, fading out over its last 0.3 s. The simulation holds while
//!   the card is opaque ([`CardTiming::title_hold_frames`]), so the card
//!   hides no history; the length fit and the estimate count that time.
//!   `in {L} seconds` is said only when the length is known: after the
//!   exact dry run (the page runs it on Start when the title card is on)
//!   or for a loop, which runs to its limit.
//! - The end card covers the last [`END_CARD_SECONDS`] of the run, fading
//!   in: the name, `first year–last year · N contributors` and `made with
//!   gource.online`. It lies in the tail (after the last commit), or ends a
//!   run that `record-max-seconds` stops. With a tail of 0 there is no
//!   frame after the last commit, so there is no end card. A tail that
//!   waits for every user to leave (`-1`) has no length before the exact
//!   dry run (the page runs it on Start then); without it the card starts
//!   3 s before the least that tail lasts, so it shows longer.
//! - Neither card takes more than half of a run that `record-max-seconds`
//!   (or the exact length) makes short.
//! - The watermark is not drawn over either card.
//!
//! The name is `record-card-name` alone; the page fills it in with the
//! repository's name, and leaves it empty for a log that may be private or
//! has no repository name. An empty name leaves its line out. With
//! `record-history=partial` no card states years or contributors, since
//! the log does not hold them all.
//!
//! Contributors are the distinct commit authors of the recorded range,
//! without automation accounts, AI agents credited as the author and
//! entries that only carry pull-request or review events. AI co-authors
//! (`Co-authored-by`) are never authors, so they are not counted either.
//! With none left, the cards state the years only. Commits dated before
//! 1980 or after 2100 (a broken clock, a zero timestamp) do not set the
//! years or the span.

use gource_core::events::{AttrKind, ChangeEvent, EventLog, StrId, Timestamp};
use gource_render::brand::WATERMARK;

use crate::engine::Overlay;
use crate::record::estimate::CommitRange;
use crate::record::stop::StopRules;
use crate::record::timing::FramePlan;

/// How long the title card shows.
pub const TITLE_CARD_SECONDS: f64 = 1.0;
/// The title card's fade out, at the end of [`TITLE_CARD_SECONDS`].
pub const TITLE_FADE_SECONDS: f64 = 0.3;
/// How long the end card shows, at most.
pub const END_CARD_SECONDS: f64 = 3.0;
/// The end card's fade in.
pub const END_FADE_SECONDS: f64 = 0.5;
/// Commit times outside these bounds (1980-01-01 and 2100-01-01, UTC) are
/// taken for a broken clock, not history.
const PLAUSIBLE_FROM: Timestamp = 315_532_800;
const PLAUSIBLE_UNTIL: Timestamp = 4_102_444_800;

const SECONDS_PER_YEAR: f64 = 365.2425 * 86_400.0;

/// What the cards can say about the recorded range.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryFacts {
    /// UTC years of the first and last commit (with a plausible date).
    pub first_year: i32,
    pub last_year: i32,
    /// Seconds from the first to the last commit.
    pub span_seconds: i64,
    pub contributors: u32,
}

/// True for an automation account by its name: GitHub's `[bot]` logins and
/// the usual bot names.
pub fn is_bot_name(name: &str) -> bool {
    let n = name.trim().to_ascii_lowercase();
    n.ends_with("[bot]")
        || n.ends_with("-bot")
        || n.ends_with(" bot")
        || n.ends_with("_bot")
        || matches!(
            n.as_str(),
            "dependabot"
                | "renovate"
                | "github-actions"
                | "greenkeeper"
                | "snyk-bot"
                | "pre-commit-ci"
                | "k8s-ci-robot"
                | "bors"
        )
}

/// The UTC year of a Unix timestamp.
pub fn utc_year(t: Timestamp) -> i32 {
    // days since 1970-01-01, then the civil date (Howard Hinnant's algorithm)
    let days = t.div_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2)) as i32
}

/// Facts of `range` in `log`, or `None` when it has no commit with a
/// plausible date.
pub fn history_facts(log: &EventLog, range: CommitRange) -> Option<HistoryFacts> {
    let mut first: Option<Timestamp> = None;
    let mut last: Option<Timestamp> = None;
    let mut people: Vec<StrId> = Vec::new();
    for i in range.start..range.end.min(log.commit_count()) {
        let commit = log.commit(i);
        // An entry with only pull-request or review events is no commit.
        if !commit
            .changes
            .iter()
            .any(|c| c.event == ChangeEvent::Commit)
        {
            continue;
        }
        let t = commit.timestamp;
        if (PLAUSIBLE_FROM..PLAUSIBLE_UNTIL).contains(&t) {
            first = Some(first.map_or(t, |f| f.min(t)));
            last = Some(last.map_or(t, |l| l.max(t)));
        }
        let automated = log
            .attr_set(commit.attrs)
            .iter()
            .any(|a| matches!(a.kind, AttrKind::Agent | AttrKind::Bot));
        if automated || is_bot_name(log.str(commit.user)) {
            continue;
        }
        people.push(commit.user);
    }
    let (first, last) = (first?, last?);
    people.sort_unstable_by_key(|s| s.0);
    people.dedup();
    Some(HistoryFacts {
        first_year: utc_year(first),
        last_year: utc_year(last),
        span_seconds: last - first,
        contributors: people.len() as u32,
    })
}

fn plural(n: u64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// How long the history spans, in whole units of the largest unit it
/// reaches (years, then months, then days), never rounded up.
pub fn span_text(seconds: i64) -> String {
    let s = seconds.max(0) as f64;
    let month = SECONDS_PER_YEAR / 12.0;
    if s >= SECONDS_PER_YEAR {
        return plural((s / SECONDS_PER_YEAR).floor() as u64, "year", "years");
    }
    if s >= month {
        return plural((s / month).floor() as u64, "month", "months");
    }
    plural(((s / 86_400.0).floor() as u64).max(1), "day", "days")
}

/// `2014–2024 · 37 contributors` (one year when both are the same; the
/// years alone with no contributor).
pub fn facts_text(f: &HistoryFacts) -> String {
    let years = if f.first_year == f.last_year {
        f.first_year.to_string()
    } else {
        format!("{}\u{2013}{}", f.first_year, f.last_year)
    };
    if f.contributors == 0 {
        return years;
    }
    format!(
        "{years} \u{b7} {}",
        plural(u64::from(f.contributors), "contributor", "contributors")
    )
}

/// The cards of one recording, resolved before its first frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cards {
    pub watermark: bool,
    /// The title card's line, or `None` for no title card.
    pub title: Option<String>,
    /// The end card's lines (heading, detail, footer), or `None`.
    pub end: Option<[String; 3]>,
}

/// Whether a title card shows: it needs a name or the history's facts.
pub fn shows_title(title_card: bool, name: &str, facts: Option<&HistoryFacts>) -> bool {
    title_card && (!name.trim().is_empty() || facts.is_some())
}

/// What the cards say: `name` is `record-card-name`, `facts` the recorded
/// range's (`None` on a partial history), `length_s` the video's length
/// when it is known (`None`: the title does not state it).
pub fn cards(
    branding: bool,
    title_card: bool,
    name: &str,
    facts: Option<&HistoryFacts>,
    length_s: Option<f64>,
) -> Cards {
    let name = name.trim();
    let title = shows_title(title_card, name, facts).then(|| {
        let Some(f) = facts else {
            return name.to_string();
        };
        let mut text = span_text(f.span_seconds);
        if let Some(length) = length_s {
            let seconds = length.round().max(1.0) as u64;
            text = format!("{text} in {}", plural(seconds, "second", "seconds"));
        }
        if name.is_empty() {
            text
        } else {
            format!("{name}: {text}")
        }
    });
    let end = branding.then(|| {
        [
            name.to_string(),
            facts.map(facts_text).unwrap_or_default(),
            format!("made with {WATERMARK}"),
        ]
    });
    Cards {
        watermark: branding,
        title,
        end,
    }
}

/// When the cards show, in output frames.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct CardTiming {
    pub fps: u32,
    /// `record-tail-seconds` in frames; `None` for `-1`.
    pub tail_frames: Option<u64>,
    /// For `-1` before the dry run: the frames the tail lasts at least.
    pub tail_estimate_frames: u64,
    /// `record-max-seconds` in frames; 0 for none.
    pub max_frames: u64,
    pub looping: bool,
    /// The run's frame count once the exact dry run measured it.
    pub exact_frames: Option<u64>,
}

impl CardTiming {
    /// The timing of a run with `stop` at `plan`'s frame rate; `tail_s` is
    /// the least the tail lasts, `exact_frames` the dry run's count.
    pub fn new(stop: &StopRules, plan: &FramePlan, tail_s: f64, exact_frames: Option<u64>) -> Self {
        CardTiming {
            fps: plan.fps,
            tail_frames: stop.tail_frames,
            tail_estimate_frames: plan.frames_in(tail_s),
            max_frames: stop.max_frames,
            looping: stop.looping,
            exact_frames,
        }
    }

    fn frames(&self, seconds: f64) -> u64 {
        (seconds * f64::from(self.fps)).round() as u64
    }

    /// `seconds` of card in frames, at most half of a run of `total`.
    fn card_frames(&self, seconds: f64, total: Option<u64>) -> u64 {
        let card = self.frames(seconds).max(1);
        total.map_or(card, |t| card.min(t / 2))
    }

    /// The title card's frames: at most half of a `record-max-seconds`
    /// run. (Not of the exact length, which counts the title's hold.)
    fn title_frames(&self) -> u64 {
        let limit = (self.max_frames > 0).then_some(self.max_frames);
        self.card_frames(TITLE_CARD_SECONDS, limit)
    }

    fn title_fade_frames(&self) -> u64 {
        self.frames(TITLE_FADE_SECONDS)
            .max(1)
            .min(self.title_frames())
    }

    /// The frames at the start of the run that hold the simulation: the
    /// title card's opaque part (none without a title card).
    pub fn title_hold_frames(&self) -> u64 {
        self.title_frames() - self.title_fade_frames()
    }

    /// Opacity of the title card at frame `n`.
    pub fn title_alpha(&self, n: u64) -> f32 {
        let end = self.title_frames();
        let fade = self.title_fade_frames();
        if n >= end {
            0.0
        } else if n + fade < end {
            1.0
        } else {
            (end - n) as f32 / (fade + 1) as f32
        }
    }

    /// The first frame of the end card, given the first frame of the tail
    /// (`finished_at`, known one frame late).
    pub fn end_start(&self, finished_at: Option<u64>) -> Option<u64> {
        let by_tail = if self.looping {
            None
        } else {
            finished_at.map(|at| {
                // The frame count of the run: measured, or the tail's.
                let total = match (self.exact_frames, self.tail_frames) {
                    (Some(total), _) => total,
                    (None, Some(tail)) => at + tail + 1,
                    // Users take at least this long to leave; the card may
                    // show longer than its 3 s, never after the run.
                    (None, None) => at + 1 + self.tail_estimate_frames,
                };
                let card = self.card_frames(END_CARD_SECONDS, Some(total));
                total.saturating_sub(card).max(at + 1)
            })
        };
        let by_limit = (self.max_frames > 0).then(|| {
            let card = self.card_frames(END_CARD_SECONDS, Some(self.max_frames));
            self.max_frames.saturating_sub(card)
        });
        match (by_tail, by_limit) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// Opacity of the end card at frame `n`.
    pub fn end_alpha(&self, n: u64, finished_at: Option<u64>) -> f32 {
        match self.end_start(finished_at) {
            Some(start) if n >= start => {
                let fade = self.frames(END_FADE_SECONDS).max(1);
                ((n - start + 1) as f32 / fade as f32).min(1.0)
            }
            _ => 0.0,
        }
    }
}

/// The overlay of frame `n`: the end card wins over the title card.
pub fn overlay_at(
    cards: &Cards,
    timing: &CardTiming,
    n: u64,
    finished_at: Option<u64>,
    out: &mut Overlay,
) {
    out.watermark = cards.watermark;
    out.card_alpha = 0.0;
    if let Some(end) = &cards.end {
        let alpha = timing.end_alpha(n, finished_at);
        if alpha > 0.0 {
            out.card_alpha = alpha;
            for (line, text) in out.card.iter_mut().zip(end) {
                line.clone_from(text);
            }
            return;
        }
    }
    if let Some(title) = &cards.title {
        let alpha = timing.title_alpha(n);
        if alpha > 0.0 {
            out.card_alpha = alpha;
            out.card[0].clone_from(title);
            out.card[1].clear();
            out.card[2].clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gource_core::events::{AttrSetId, Attribution, ChangeKind, FileChange};

    fn change(log: &mut EventLog, path: &str, event: ChangeEvent) -> FileChange {
        FileChange {
            path: log.intern(path),
            kind: ChangeKind::Modify,
            colour: None,
            event,
        }
    }

    #[test]
    fn years_are_utc_calendar_years() {
        assert_eq!(utc_year(0), 1970);
        assert_eq!(utc_year(-1), 1969);
        assert_eq!(utc_year(1_704_067_199), 2023); // 2023-12-31T23:59:59Z
        assert_eq!(utc_year(1_704_067_200), 2024);
        assert_eq!(utc_year(951_782_400), 2000); // 2000-02-29
    }

    #[test]
    fn spans_read_in_whole_units_never_rounded_up() {
        let year = SECONDS_PER_YEAR as i64;
        assert_eq!(span_text(10 * year + 1000), "10 years");
        assert_eq!(span_text(year), "1 year");
        assert_eq!(span_text(year * 3 / 2 + 1), "1 year");
        assert_eq!(span_text(2 * year - 1), "1 year");
        assert_eq!(span_text(year / 2), "6 months");
        assert_eq!(span_text(86_400 * 40), "1 month");
        assert_eq!(span_text(86_400 * 3), "3 days");
        assert_eq!(span_text(0), "1 day");
    }

    #[test]
    fn known_bots_are_bots() {
        for name in [
            "k8s-ci-robot",
            "bors",
            "Bors",
            "dependabot[bot]",
            "renovate-bot",
        ] {
            assert!(is_bot_name(name), "{name}");
        }
        for name in ["Ada", "robot", "borsch"] {
            assert!(!is_bot_name(name), "{name}");
        }
    }

    fn whole(log: &EventLog) -> CommitRange {
        CommitRange {
            start: 0,
            end: log.commit_count(),
        }
    }

    #[test]
    fn contributors_leave_out_bots_agents_and_review_only_entries() {
        let mut log = EventLog::new();
        let file = change(&mut log, "/a.rs", ChangeEvent::Commit);
        let review = change(&mut log, "/pr/1", ChangeEvent::ReviewApproved);
        let claude = log.intern("claude");
        let agent = log.intern_attr_set(&[Attribution {
            kind: AttrKind::Agent,
            id: claude,
            model: None,
        }]);
        let assist = log.intern_attr_set(&[Attribution {
            kind: AttrKind::Assist,
            id: claude,
            model: None,
        }]);
        let push = |log: &mut EventLog, t: i64, who: &str, c: FileChange, attrs: AttrSetId| {
            let user = log.intern(who);
            log.push_commit_attr(t, user, [c], 0, attrs);
        };
        let none = AttrSetId::NONE;
        push(&mut log, 1_400_000_000, "Ada", file, none); // 2014
        push(&mut log, 1_500_000_000, "Ada", file, none);
        push(&mut log, 1_500_000_100, "Grace", file, assist);
        push(&mut log, 1_500_000_200, "dependabot[bot]", file, none);
        push(&mut log, 1_500_000_300, "renovate-bot", file, none);
        push(&mut log, 1_500_000_400, "k8s-ci-robot", file, none);
        push(&mut log, 1_600_000_000, "Claude", file, agent);
        push(&mut log, 1_720_000_000, "Reviewer", review, none); // 2024, review only
        let facts = history_facts(&log, whole(&log)).unwrap();
        assert_eq!(facts.contributors, 2, "Ada and Grace");
        assert_eq!(
            (facts.first_year, facts.last_year),
            (2014, 2020),
            "the review entry is no commit"
        );
        assert_eq!(facts_text(&facts), "2014\u{2013}2020 \u{b7} 2 contributors");
        let one = history_facts(&log, CommitRange { start: 0, end: 1 }).unwrap();
        assert_eq!(facts_text(&one), "2014 \u{b7} 1 contributor");
        assert_eq!(history_facts(&log, CommitRange { start: 7, end: 8 }), None);
    }

    #[test]
    fn a_history_of_bots_only_states_its_years() {
        let mut log = EventLog::new();
        let file = change(&mut log, "/a.rs", ChangeEvent::Commit);
        for (t, who) in [(1_400_000_000, "dependabot[bot]"), (1_720_000_000, "bors")] {
            let user = log.intern(who);
            log.push_commit_attr(t, user, [file], 0, AttrSetId::NONE);
        }
        let facts = history_facts(&log, whole(&log)).unwrap();
        assert_eq!(facts.contributors, 0);
        assert_eq!(facts_text(&facts), "2014\u{2013}2024");
        let c = cards(true, false, "o/r", Some(&facts), None);
        assert_eq!(c.end.unwrap()[1], "2014\u{2013}2024");
    }

    #[test]
    fn implausible_dates_do_not_set_the_years() {
        let mut log = EventLog::new();
        let file = change(&mut log, "/a.rs", ChangeEvent::Commit);
        let ada = log.intern("Ada");
        for t in [0, 1_400_000_000, 1_720_000_000, 5_000_000_000] {
            log.push_commit_attr(t, ada, [file], 0, AttrSetId::NONE);
        }
        let facts = history_facts(&log, whole(&log)).unwrap();
        assert_eq!((facts.first_year, facts.last_year), (2014, 2024));
        assert_eq!(span_text(facts.span_seconds), "10 years");
        assert_eq!(facts.contributors, 1);
        // Nothing plausible at all: no facts.
        assert_eq!(history_facts(&log, CommitRange { start: 0, end: 1 }), None);
    }

    #[test]
    fn cards_follow_the_name_the_history_and_the_options() {
        let facts = HistoryFacts {
            first_year: 2014,
            last_year: 2024,
            span_seconds: (10.2 * SECONDS_PER_YEAR) as i64,
            contributors: 37,
        };
        let c = cards(true, true, "owner/repo", Some(&facts), Some(29.6));
        assert!(c.watermark);
        assert_eq!(
            c.title.as_deref(),
            Some("owner/repo: 10 years in 30 seconds")
        );
        assert_eq!(
            c.end,
            Some([
                "owner/repo".into(),
                "2014\u{2013}2024 \u{b7} 37 contributors".into(),
                "made with gource.online".into()
            ])
        );
        // A length that is not known is not stated.
        let c = cards(true, true, "owner/repo", Some(&facts), None);
        assert_eq!(c.title.as_deref(), Some("owner/repo: 10 years"));
        // A local log with no repository name: no name line.
        let c = cards(true, true, " ", Some(&facts), Some(15.0));
        assert_eq!(c.title.as_deref(), Some("10 years in 15 seconds"));
        assert_eq!(c.end.as_ref().unwrap()[0], "");
        // A partial history: no years and no contributors anywhere.
        let c = cards(true, true, "owner/repo", None, Some(30.0));
        assert_eq!(c.title.as_deref(), Some("owner/repo"));
        assert_eq!(c.end.as_ref().unwrap()[1], "");
        assert_eq!(cards(true, true, "", None, Some(30.0)).title, None);
        // Both off: nothing.
        assert_eq!(
            cards(false, false, "owner/repo", Some(&facts), Some(30.0)),
            Cards::default()
        );
    }

    fn timing(tail_frames: Option<u64>) -> CardTiming {
        CardTiming {
            fps: 30,
            tail_frames,
            tail_estimate_frames: 0,
            max_frames: 0,
            looping: false,
            exact_frames: None,
        }
    }

    #[test]
    fn the_title_card_covers_the_first_second_and_holds_while_opaque() {
        let t = timing(Some(150));
        assert_eq!(t.title_hold_frames(), 21, "1 s less the 0.3 s fade");
        assert_eq!(t.title_alpha(0), 1.0);
        assert_eq!(t.title_alpha(20), 1.0);
        assert!(t.title_alpha(21) < 1.0);
        assert!(t.title_alpha(25) > 0.0 && t.title_alpha(25) < 1.0);
        assert!(t.title_alpha(29) > 0.0);
        assert_eq!(t.title_alpha(30), 0.0);
        // A run limited to 1 s: the title card takes half of it.
        let short = CardTiming {
            max_frames: 30,
            ..t
        };
        assert_eq!(short.title_alpha(15), 0.0);
        assert!(short.title_alpha(14) > 0.0);
        assert_eq!(short.title_hold_frames(), 6);
    }

    #[test]
    fn the_end_card_covers_the_end_of_the_tail_or_the_limit() {
        // A 5 s tail at 30 fps from frame 600: the last frame is 750.
        let t = timing(Some(150));
        assert_eq!(t.end_start(None), None);
        assert_eq!(t.end_start(Some(600)), Some(661));
        assert_eq!(t.end_alpha(660, Some(600)), 0.0);
        assert!(t.end_alpha(661, Some(600)) > 0.0);
        assert_eq!(t.end_alpha(750, Some(600)), 1.0);
        // The dry run's count says the same.
        let exact = CardTiming {
            exact_frames: Some(751),
            ..t
        };
        assert_eq!(exact.end_start(Some(600)), Some(661));
        // A tail shorter than the card: the whole tail after its first frame.
        let short = timing(Some(30));
        assert_eq!(short.end_start(Some(600)), Some(601));
        // No tail at all: no end card (the last frame is the tail's first).
        let none = timing(Some(0));
        assert_eq!(none.end_alpha(600, Some(600)), 0.0);
        // A loop has no tail; only its limit ends it.
        let looping = CardTiming {
            looping: true,
            max_frames: 900,
            ..t
        };
        assert_eq!(looping.end_start(Some(100)), Some(810));
    }

    #[test]
    fn until_every_user_has_left_the_end_card_ends_the_run() {
        // The tail waits for every user to leave, about 13 s.
        let until = CardTiming {
            tail_estimate_frames: 390,
            ..timing(None)
        };
        // Estimated: the card's 3 s before the estimated end.
        assert_eq!(until.end_start(Some(600)), Some(600 + 1 + 390 - 90));
        // Measured: the card's 3 s before the measured end.
        let exact = CardTiming {
            exact_frames: Some(1_000),
            ..until
        };
        assert_eq!(exact.end_start(Some(600)), Some(910));
        assert_eq!(exact.end_alpha(909, Some(600)), 0.0);
        assert!(exact.end_alpha(910, Some(600)) > 0.0);
        // An estimated tail shorter than the card: from the tail's start.
        let quick = CardTiming {
            tail_estimate_frames: 10,
            ..timing(None)
        };
        assert_eq!(quick.end_start(Some(600)), Some(601));
    }

    #[test]
    fn short_limits_leave_half_the_run_to_history() {
        // A maximum length cuts the run before the tail: the card ends it.
        let limited = CardTiming {
            max_frames: 450,
            ..timing(Some(150))
        };
        assert_eq!(limited.end_start(None), Some(360));
        assert_eq!(limited.end_start(Some(600)), Some(360));
        // A 2 s limit: the card takes the second half, not all of it.
        let two = CardTiming {
            max_frames: 60,
            ..timing(Some(150))
        };
        assert_eq!(two.end_start(None), Some(30));
        assert_eq!(two.end_alpha(29, None), 0.0);
        // A 1 s run measured by the dry run: half of it.
        let tiny = CardTiming {
            exact_frames: Some(30),
            ..timing(Some(20))
        };
        assert_eq!(tiny.end_start(Some(9)), Some(15));
    }

    #[test]
    fn the_end_card_wins_over_the_title_card() {
        let c = cards(true, true, "o/r", None, Some(2.0));
        let t = timing(Some(30));
        let mut o = Overlay::default();
        overlay_at(&c, &t, 0, None, &mut o);
        assert_eq!(
            (o.card_alpha, o.card[0].as_str(), o.card[2].as_str()),
            (1.0, "o/r", "")
        );
        // Half of the 32 frames is the end card's, over the title card.
        overlay_at(&c, &t, 20, Some(1), &mut o);
        assert!(o.card_alpha > 0.0);
        assert_eq!(o.card[2], "made with gource.online");
        overlay_at(&c, &t, 40, None, &mut o);
        assert_eq!(o.card_alpha, 0.0);
        assert!(o.watermark);
    }
}
