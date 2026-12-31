//! What a filter says of the stickers on an object: "stickered" and "with an art sticker on it".

use super::Noun;
use crate::render::stickers::sticker;
use crate::render::words::with_article;
use vellum_card::StickerKind;

/// Adds "stickered", or "with an art sticker on it" for one kind.
pub(super) fn add(noun: &mut Noun, kind: Option<StickerKind>) {
    if kind.is_none() {
        noun.adjectives.push("stickered".to_owned());
        return;
    }
    let name = sticker(kind);
    noun.numbered_suffix(
        format!("with {} on it", with_article(name)),
        format!("with {name}s on them"),
    );
}
