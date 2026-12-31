//! What effects count on name stickers ([`vellum_card::Amount::NameStickers`]).
//!
//! Implements: none. The letters are `vellum_card::NameMetric`'s.

use vellum_card::{NameMetric, Objects};
use vellum_kernel::effects::Placed;

use crate::interpret::scene::Scene;
use crate::layout::{Layout, UnsignedNumber as _};

impl<L: Layout> Scene<'_, L> {
    /// What `metric` counts on the name stickers on the objects `on` names, or on those just placed:
    /// the latest stickers on the objects the instruction before acted on, as many as it placed.
    pub(super) fn on_name_stickers(&self, on: Option<&'static Objects>, metric: NameMetric) -> i64 {
        // See CR 608.2h: a source that has left is read as it last existed on the battlefield,
        // though the card it became may have no sticker now.
        let departed = match on {
            Some(Objects::This) if self.source().is_none() => self.subject.of.source,
            _ => None,
        };
        let stickers: Vec<Placed> = match departed {
            Some(source) => self.s.last_known_stickers(source).collect(),
            None => self.stickers_now(on),
        };
        let chosen = self.registers.letter;
        let count = (stickers.iter())
            .map(|sticker| sticker.counted(metric, chosen))
            .sum::<usize>();
        i64::try_from(count).unwrap_or(i64::MAX)
    }

    /// The stickers on the objects `on` names, or those the instruction before placed.
    fn stickers_now(&self, on: Option<&'static Objects>) -> Vec<Placed> {
        let placed = self.registers.outcome;
        let slots = match on {
            Some(objects) => self.objects(*objects),
            None => placed.objects,
        };
        let mut stickers = slots.one_per_stack().fold(Vec::new(), |mut all, slot| {
            all.extend(self.s.stickers(slot));
            all
        });
        if on.is_none() {
            vellum_kernel::sorting::by(&mut stickers, |a, b| b.timestamp.cmp(&a.timestamp));
            stickers.truncate(placed.number.to_usize());
        }
        stickers
    }
}
