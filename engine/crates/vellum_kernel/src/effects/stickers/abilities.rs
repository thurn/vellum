//! The abilities of ability stickers and the totals of power and toughness stickers.
//!
//! An ability sticker's abilities are those that a definition of the game's table grants
//! ([`GameTable::sticker_grants`]), so an object with the sticker has them as it has any ability
//! that another object grants it: the layers write a permanent's in the table of grants, and
//! [`State::card_grants`] reads those of a card or a spell from its stickers.
//!
//! Implements: CR 123.7, CR 123.8a

use vellum_card::{Keywords, Modification, Objects, StickerFace};

use super::{Affects, Kinds, Payload};
use crate::layout::{Layout, index};
use crate::object::{GrantRef, GrantSource};
use crate::state::State;
use crate::table::GameTable;

/// An ability that an ability sticker on a permanent gives it.
#[derive(Clone, Copy, Debug)]
pub struct StickerGrant<L: Layout> {
    pub slot: L::Slot,
    pub grant: GrantRef<L>,
    /// Which sticker gives it ([`GrantSource::Sticker`]).
    pub source: GrantSource<L>,
    /// The sticker's.
    pub timestamp: u16,
}

impl<L: Layout> State<L> {
    /// The abilities that the ability stickers on permanents give those permanents, for layer 6
    /// ([CR 123.7]): "An ability sticker on a permanent or on a card in a zone other than the
    /// battlefield causes that object to gain the ability that is printed on that sticker."
    ///
    /// [CR 123.7]: https://yawgatog.com/resources/magic-rules/#R1237
    #[cold]
    #[inline(never)]
    pub fn permanents_sticker_grants(&self, t: &GameTable) -> Vec<StickerGrant<L>> {
        let mut found = Vec::new();
        for (place, e) in self.effects.of(Kinds::STICKER).iter().enumerate() {
            let (Affects::Object { slot, .. }, Payload::Sticker { id, .. }) =
                (e.affected, e.payload)
            else {
                continue;
            };
            let o = self.object(slot);
            let sheet = (o.owner().filter(|_| o.on_battlefield()))
                .and_then(|owner| self.sheets(owner).find(|&(at, _)| at == id.sheet));
            let Some((_, sheet)) = sheet else {
                continue;
            };
            found.extend(
                t.sticker_grants::<L>(sheet, id.slot)
                    .map(|grant| StickerGrant {
                        slot,
                        grant,
                        source: GrantSource::Sticker(index::<L>(place)),
                        timestamp: e.timestamp,
                    }),
            );
        }
        found
    }

    /// The timestamp of the sticker that a [`GrantSource::Sticker`] names.
    #[cold]
    pub fn sticker_timestamp(&self, place: L::Index) -> Option<u16> {
        let place: usize = place.into();
        let entry = self.effects.of(Kinds::STICKER).get(place)?;
        matches!(entry.payload, Payload::Sticker { .. }).then_some(entry.timestamp)
    }

    /// The abilities printed on the ability stickers on the object in `slot`, by the timestamps of
    /// the stickers ([CR 123.7a]): "it refers to the ability that sticker grants to the object it is
    /// on, even if the object it is on doesn’t currently have that ability due to another effect."
    ///
    /// [CR 123.7a]: https://yawgatog.com/resources/magic-rules/#R1237a
    #[cold]
    #[inline(never)]
    pub fn sticker_grants(&self, t: &GameTable, slot: L::Slot) -> Vec<GrantRef<L>> {
        (self.stickers(slot).iter())
            .flat_map(|placed| t.sticker_grants::<L>(placed.sheet, placed.id.slot))
            .collect()
    }

    /// [`State::sticker_grants`] of a card or a spell, which no layer results give it. A card in a
    /// graveyard that an effect takes all abilities from has only those of the stickers with a later
    /// timestamp than that effect's (see CR 613.7). With no sheet in the game, one AND.
    #[inline]
    pub(crate) fn sticker_grants_elsewhere(
        &self,
        t: &GameTable,
        slot: L::Slot,
    ) -> Vec<GrantRef<L>> {
        if self.has_sheets() && self.keyed.contains(slot) && !self.object(slot).on_battlefield() {
            self.sticker_grants_kept(t, slot)
        } else {
            Vec::new()
        }
    }

    #[cold]
    #[inline(never)]
    fn sticker_grants_kept(&self, t: &GameTable, slot: L::Slot) -> Vec<GrantRef<L>> {
        let lost = self.last_graveyard_ability_loss(t, slot);
        (self.stickers(slot).iter())
            .filter(|placed| lost.is_none_or(|(_, since)| placed.timestamp > since))
            .flat_map(|placed| t.sticker_grants::<L>(placed.sheet, placed.id.slot))
            .collect()
    }

    /// The keywords that ability stickers give the card or the spell in `slot`. Each is a static
    /// ability of the sticker that says "this has [keyword]". With no sheet in the game, one AND.
    #[inline]
    pub(crate) fn sticker_keywords_elsewhere(&self, t: &GameTable, slot: L::Slot) -> Keywords {
        let mut keywords = Keywords::NONE;
        for grant in self.sticker_grants_elsewhere(t, slot) {
            let layer = (grant.ability(t).layer())
                .filter(|spec| spec.affected == Objects::This && spec.condition.is_none());
            for modification in layer.map_or(&[][..], |spec| spec.modifications) {
                if let Modification::AddKeywords(given) = *modification {
                    keywords = keywords.union(given);
                }
            }
        }
        keywords
    }

    /// The total power, or with `toughness` the total toughness, printed on the power and toughness
    /// stickers on the object in `slot` ([CR 123.8a]): "An effect that refers to the power and/or
    /// toughness of a sticker refers only to the printed power and/or toughness values on a power
    /// and toughness sticker." A sticker that another one overrides counts too.
    ///
    /// [CR 123.8a]: https://yawgatog.com/resources/magic-rules/#R1238a
    pub fn sticker_total(&self, slot: L::Slot, toughness: bool) -> i64 {
        if !self.is_stickered(slot, None) {
            return 0;
        }
        (self.stickers(slot).iter())
            .map(|placed| match placed.printed().face {
                StickerFace::PowerToughness(_, size) if toughness => i64::from(size),
                StickerFace::PowerToughness(size, _) => i64::from(size),
                StickerFace::Name(_) | StickerFace::Art(_) | StickerFace::Ability(_) => 0,
            })
            .sum()
    }
}
