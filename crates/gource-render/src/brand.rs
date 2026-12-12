// SPDX-License-Identifier: GPL-3.0-or-later

//! A recording's branding (`HudView::brand`): the `gource.online` mark at
//! the bottom right and the title and end cards, text only. The page sets
//! none of it in the live view; the recorder fills it per frame.
//!
//! Sizes are logical pixels. A recording's `ui_scale` is its shorter side
//! over 1080, so the logical shorter side is 1080 for every preset size and
//! these sizes read the same in landscape, portrait and square videos.

use glam::{Vec2, Vec4};

use gource_core::view::{BrandView, SceneView};

use crate::emit::vertex;
use crate::text::{Font, Mode};
use crate::{GlyphSource, QuadVertex};

/// The watermark's text.
pub const WATERMARK: &str = "gource.online";
/// The watermark's opacity.
pub const WATERMARK_ALPHA: f32 = 0.4;
const WATERMARK_SIZE: i32 = 20;
const WATERMARK_MARGIN: f32 = 14.0;

/// The card's background (#0b0e14).
const CARD_BACKGROUND: [f32; 3] = [0.043, 0.055, 0.078];
/// Largest size of each card line: heading, detail, footer.
const CARD_SIZES: [i32; 3] = [60, 34, 26];
const CARD_SMALLEST: i32 = 12;
/// Opacity of each card line at full card opacity.
const CARD_LINE_ALPHA: [f32; 3] = [1.0, 0.85, 0.6];
/// The widest line, as a share of the frame's width.
const CARD_WIDTH: f32 = 0.88;

/// The watermark at the bottom right.
pub(crate) fn watermark(
    glyphs: &mut dyn GlyphSource,
    scale: f32,
    display: (i32, i32),
    out: &mut Vec<QuadVertex>,
) {
    let (dw, dh) = (display.0 as f32, display.1 as f32);
    let font = Font::grab(glyphs, WATERMARK_SIZE, scale)
        .with_shadow(true)
        .with_round(true)
        .with_align_top(false);
    let x = dw - WATERMARK_MARGIN - font.width(glyphs, WATERMARK);
    font.draw(
        glyphs,
        out,
        Mode::Immediate,
        x,
        dh - WATERMARK_MARGIN,
        WATERMARK,
        Vec4::new(1.0, 1.0, 1.0, WATERMARK_ALPHA),
    );
}

/// The card's background quad over the whole frame.
pub(crate) fn card_background(
    brand: &BrandView,
    scale: f32,
    display: (i32, i32),
    out: &mut Vec<QuadVertex>,
) {
    let [r, g, b] = CARD_BACKGROUND;
    let colour = Vec4::new(r, g, b, brand.card_alpha.clamp(0.0, 1.0));
    let (w, h) = (display.0 as f32 * scale, display.1 as f32 * scale);
    out.extend_from_slice(&[
        vertex(Vec2::new(0.0, 0.0), colour, [0.0, 0.0]),
        vertex(Vec2::new(0.0, h), colour, [0.0, 0.0]),
        vertex(Vec2::new(w, h), colour, [0.0, 0.0]),
        vertex(Vec2::new(w, 0.0), colour, [0.0, 0.0]),
    ]);
}

/// The largest font up to `size` in which `text` fits `width`.
fn fitting_font(
    glyphs: &mut dyn GlyphSource,
    text: &str,
    size: i32,
    scale: f32,
    width: f32,
) -> Font {
    let mut size = size;
    loop {
        let font = Font::grab(glyphs, size, scale).with_round(true);
        if size <= CARD_SMALLEST || font.width(glyphs, text) <= width {
            return font;
        }
        size -= 2;
    }
}

/// The card's lines, centred as one block.
pub(crate) fn card_text(
    view: &SceneView,
    brand: &BrandView,
    glyphs: &mut dyn GlyphSource,
    scale: f32,
    display: (i32, i32),
    out: &mut Vec<QuadVertex>,
) {
    let (dw, dh) = (display.0 as f32, display.1 as f32);
    let alpha = brand.card_alpha.clamp(0.0, 1.0);
    let width = dw * CARD_WIDTH;
    let mut fonts: [Option<Font>; 3] = [None; 3];
    let mut height = 0.0;
    let mut lines = 0;
    for (i, line) in brand.card.iter().enumerate() {
        let Some(line) = line.filter(|l| !l.is_empty()) else {
            continue;
        };
        let font = fitting_font(glyphs, view.str(line), CARD_SIZES[i], scale, width);
        height += font.max_height();
        lines += 1;
        fonts[i] = Some(font);
    }
    if lines == 0 {
        return;
    }
    let gap = CARD_SIZES[1] as f32 * 0.6;
    height += gap * (lines - 1) as f32;
    let mut y = ((dh - height) * 0.5).max(0.0);
    for (i, line) in brand.card.iter().enumerate() {
        let (Some(line), Some(font)) = (line, fonts[i]) else {
            continue;
        };
        let text = view.str(*line);
        let x = ((dw - font.width(glyphs, text)) * 0.5).max(0.0);
        font.draw(
            glyphs,
            out,
            Mode::Immediate,
            x,
            y,
            text,
            Vec4::new(1.0, 1.0, 1.0, alpha * CARD_LINE_ALPHA[i]),
        );
        y += font.max_height() + gap;
    }
}
