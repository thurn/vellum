//! The name a continuous effect sets for a permanent: one of a static ability, or one of a
//! resolved spell or ability. A static ability sets a printed name or the one its permanent last
//! chose. And the names of all cards of a kind, which a static ability adds to those a permanent has.
//!
//! Implements: CR 612.8

use vellum_card::{ChosenKind, LayerSpec, Modification, Objects};

use crate::chosen::ChosenValue;
use crate::effects::{LayerChange, Permanents};
use crate::filter::{AllNames, UNLISTED_NAME};
use crate::layout::Layout;
use crate::query::sticker_names::kept_words;
use crate::state::State;
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
    /// The name that effects give the object in `slot`: its name with the words of its name stickers
    /// ([`State::names_changed`]), or the one an effect sets for a permanent
    /// ([`vellum_card::Modification::SetName`]), or none where its own name stands ([CR 612.8]):
    /// "Some cards create a continuous effect that sets the name of an object. This changes the
    /// text that represents the object’s name. That object loses any names it had and has only
    /// the specified name." Honest Work names the enchanted creature Humble Merchant.
    /// [`State::permanent_name`] is the name the rules read.
    ///
    /// The name is found as it is asked for rather than kept with the layer results, so a game
    /// whose cards set no name pays one test of the table and the layers pay nothing.
    ///
    /// [CR 612.8]: https://yawgatog.com/resources/magic-rules/#R6128
    #[inline]
    pub fn name_set(&self, t: &GameTable, slot: L::Slot) -> Option<&'static str> {
        self.names_changed(t, slot)[0]
    }

    /// [`State::name_set`] with the second name too, which only a split card or a Room that has a
    /// name sticker has.
    #[inline]
    pub fn names_changed(&self, t: &GameTable, slot: L::Slot) -> [Option<&'static str>; 2] {
        if t.can(Capability::SetsNames) {
            self.names_changed_now(t, slot)
        } else {
            [None, None]
        }
    }

    #[cold]
    #[inline(never)]
    fn names_changed_now(&self, t: &GameTable, slot: L::Slot) -> [Option<&'static str>; 2] {
        let set = (self.object(slot).on_battlefield())
            .then(|| self.name_set_now(t, slot))
            .flatten();
        self.stickered_names(t, slot, set)
    }

    /// The name set by the static ability or the resolved effect with the latest timestamp among
    /// those that affect the permanent in `slot` (see [CR 613.7]): "An effect with an earlier
    /// timestamp is applied before an effect with a later timestamp." The ability counts even if its permanent has
    /// lost it, since abilities are removed in layer 6, after layer 3 (see [CR 613.6]): "If an
    /// effect starts to apply in one layer and/or sublayer, it will continue to be applied to
    /// the same set of objects in each other applicable layer and/or sublayer, even if the
    /// ability generating the effect is removed during this process."
    ///
    /// [CR 613.6]: https://yawgatog.com/resources/magic-rules/#R6136
    /// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
    #[cold]
    #[inline(never)]
    pub(super) fn name_set_now(&self, t: &GameTable, slot: L::Slot) -> Option<(u16, &'static str)> {
        let of = |from: L::Slot, spec: &LayerSpec| {
            // The card table admits a name only of these two.
            let affects = spec.affected == Objects::This && from == slot
                || spec.affected == Objects::AttachedTo
                    && self.object(from).attached_to() == Some(slot);
            affects
                .then(|| (spec.modifications.iter()).find_map(|m| self.name_given(t, from, m)))
                .flatten()
        };
        let resolved = self.layer_effects().filter_map(|(effect, on, change)| {
            let LayerChange::SetName(number) = change else {
                return None;
            };
            let affects = match on {
                Permanents::One(object) => object.slot == slot,
                Permanents::Set(set) => self.locked_in(set).contains(slot),
            };
            affects.then(|| (effect.timestamp, t.resolved_name(number)))
        });
        self.battlefield()
            .iter()
            .filter_map(|&from| {
                let abilities = self.definition(from).face(t).abilities;
                let name = (abilities.iter().filter_map(vellum_card::Ability::layer))
                    .find_map(|spec| of(from, spec))?;
                Some((self.object(from).timestamp(), name))
            })
            .chain(resolved)
            .max_by_key(|&(timestamp, _)| timestamp)
    }

    /// The names of all cards of a kind that the permanent in `slot` has in addition to its own
    /// ([`Modification::AllNames`]), as the creature equipped by Spy Kit has "all names of
    /// nonlegendary creature cards in addition to its name". A name set later takes them away (see
    /// [CR 612.8]): "That object loses any names it had and has only the specified name."
    ///
    /// Found as it is asked for, as [`State::name_set`] is.
    ///
    /// [CR 612.8]: https://yawgatog.com/resources/magic-rules/#R6128
    #[inline]
    pub(crate) fn all_names(&self, t: &GameTable, slot: L::Slot) -> Option<AllNames> {
        if t.can(Capability::AddsAllNames) && self.object(slot).on_battlefield() {
            self.all_names_now(t, slot)
        } else {
            None
        }
    }

    /// Whether `name` is among the names [`State::all_names`] gives the permanent in `slot`.
    #[inline]
    pub(crate) fn has_among_all_names(&self, t: &GameTable, slot: L::Slot, name: &str) -> bool {
        (self.all_names(t, slot)).is_some_and(|all| all.include(name))
    }

    #[cold]
    #[inline(never)]
    fn all_names_now(&self, t: &GameTable, slot: L::Slot) -> Option<AllNames> {
        let (timestamp, filter) = (self.battlefield().iter())
            .filter_map(|&from| {
                let abilities = self.definition(from).face(t).abilities;
                let specs = abilities.iter().filter_map(vellum_card::Ability::layer);
                let filter = specs
                    .filter(|spec| {
                        // The card table admits all names only of these two.
                        spec.affected == Objects::This && from == slot
                            || spec.affected == Objects::AttachedTo
                                && self.object(from).attached_to() == Some(slot)
                    })
                    .flat_map(|spec| spec.modifications)
                    .find_map(Modification::adds_all_names)?;
                Some((self.object(from).timestamp(), filter))
            })
            .max_by_key(|&(timestamp, _)| timestamp)?;
        let set = (t.can(Capability::SetsNames))
            .then(|| self.name_set_now(t, slot))
            .flatten();
        let kept = set.is_none_or(|(set, _)| set < timestamp);
        kept.then(|| AllNames {
            cards: t.cards(),
            filter,
            stickers: kept_words(self.name_stickers_since(slot, Some((timestamp, "")))),
        })
    }

    /// The name that `modification`, of a static ability of the permanent in `from`, gives: the
    /// printed one, or the last name that permanent chose. A permanent that chose none, such as one
    /// that became a copy of Psychic Paper while attached, gives none (see [CR 607.2d]): "The second
    /// ability refers only to a choice made as a result of the first ability."
    ///
    /// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
    fn name_given(
        &self,
        t: &GameTable,
        from: L::Slot,
        modification: &Modification,
    ) -> Option<&'static str> {
        if let Modification::Chosen {
            kind: kind @ ChosenKind::CardName,
            ..
        } = *modification
        {
            let chosen: ChosenValue<L> = self.chosen_of(from, kind)?;
            Some(chosen.card_name(t).unwrap_or(UNLISTED_NAME))
        } else {
            modification.sets_name()
        }
    }
}
