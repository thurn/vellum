//! What effects count on name stickers ([`vellum_card::Amount::NameStickers`]).
//!
//! Implements: none. The letters are `vellum_card::NameMetric`'s.

use vellum_card::{NameMetric, Objects, StickerFace};

use crate::interpret::scene::Scene;
use crate::layout::{Layout, UnsignedNumber as _};

impl<L: Layout> Scene<'_, L> {
    /// What `metric` counts on the name stickers on the objects `on` names, or on those just placed:
    /// the latest stickers on the objects the instruction before acted on, as many as it placed.
    pub(super) fn on_name_stickers(&self, on: Option<&'static Objects>, metric: NameMetric) -> i64 {
        let placed = self.registers.outcome;
        let slots = match on {
            Some(objects) => self.objects(*objects),
            None => placed.objects,
        };
        let mut stickers = slots.fold(Vec::new(), |mut all, slot| {
            all.extend(self.s.stickers(slot));
            all
        });
        if on.is_none() {
            vellum_kernel::sorting::by(&mut stickers, |a, b| b.timestamp.cmp(&a.timestamp));
            stickers.truncate(placed.number.to_usize());
        }
        let chosen = self.registers.letter;
        let count = (stickers.iter())
            .map(|sticker| match sticker.printed().face {
                StickerFace::Name(words) => metric.of(words, chosen),
                StickerFace::Art(_) | StickerFace::Ability(_) | StickerFace::PowerToughness(..) => {
                    0
                }
            })
            .sum::<usize>();
        i64::try_from(count).unwrap_or(i64::MAX)
    }
}
