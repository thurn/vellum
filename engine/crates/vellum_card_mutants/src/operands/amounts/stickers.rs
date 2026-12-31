//! Neighbours of the totals of power and toughness stickers.

use vellum_card::{Amount, Objects};

use super::super::super::{Neighbours, leak};
use super::super::objects;

/// The stickers on other objects, and the other of the two numbers printed on them.
pub(super) fn total(on: Objects, toughness: bool) -> Neighbours<Amount> {
    let mut out: Neighbours<Amount> = objects(on)
        .into_iter()
        .map(|(name, on)| {
            let on = leak(on);
            (name, Amount::StickerTotal { on, toughness })
        })
        .collect();
    let other = Amount::StickerTotal {
        on: leak(on),
        toughness: !toughness,
    };
    out.push(("the stickers' other number".to_owned(), other));
    out
}
