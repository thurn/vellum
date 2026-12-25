//! The name a continuous effect sets for a permanent: one of a static ability, or one of a
//! resolved spell or ability.
//!
//! Implements: CR 612.8

use vellum_card::{LayerSpec, Objects};

use crate::effects::{LayerChange, Permanents};
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
    /// The name an effect sets for the permanent in `slot`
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
        if t.can(Capability::SetsNames) && self.object(slot).on_battlefield() {
            self.name_set_now(t, slot)
        } else {
            None
        }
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
    fn name_set_now(&self, t: &GameTable, slot: L::Slot) -> Option<&'static str> {
        let of = |from: L::Slot, spec: &LayerSpec| {
            // The card table admits a name only of these two.
            let affects = spec.affected == Objects::This && from == slot
                || spec.affected == Objects::AttachedTo
                    && self.object(from).attached_to() == Some(slot);
            affects
                .then(|| {
                    spec.modifications
                        .iter()
                        .find_map(vellum_card::Modification::sets_name)
                })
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
            .map(|(_, name)| name)
    }
}
