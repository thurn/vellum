//! Changes that apply to an individual spell while it is on the stack.
//!
//! Implements: none. Reads the resolved effects stored by [`State::start_layer_on_spell`].

use super::{LayerChange, Layout, State, Zone};

impl<L: Layout> State<L> {
    /// The spell's layer 5 changes in timestamp order (see [CR 613.1e]):
    /// "Color-changing effects are applied."
    ///
    /// [CR 613.1e]: https://yawgatog.com/resources/magic-rules/#R6131e
    pub(super) fn spell_color_changes(
        &self,
        (slot, zone): (L::Slot, Zone),
    ) -> impl Iterator<Item = (u16, LayerChange)> {
        (zone == Zone::Stack && self.keyed.contains(slot) && self.has_layer_effects())
            .then(|| self.object_ref(slot))
            .into_iter()
            .flat_map(move |spell| {
                self.layer_effects()
                    .filter_map(move |(effect, on, change)| {
                        if on != crate::effects::Permanents::One(spell) {
                            return None;
                        }
                        let color = if let LayerChange::SetColors(set) = change {
                            LayerChange::SetColors(set)
                        } else if let LayerChange::AddColors(add) = change {
                            LayerChange::AddColors(add)
                        } else {
                            return None;
                        };
                        Some((effect.timestamp, color))
                    })
            })
    }

    /// The changes of card types and subtypes that resolved effects make to the spell in `slot`, in
    /// the order they began, as "it is a Vampire in addition to its other types" says of a spell
    /// cast by a permission ([`State::start_layer_on_spell`]). With no layer change live, one AND.
    pub(super) fn spell_type_changes(&self, slot: L::Slot) -> impl Iterator<Item = LayerChange> {
        let spell = self.object_ref(slot);
        self.layer_effects()
            .filter(move |(_, on, _)| *on == crate::effects::Permanents::One(spell))
            .filter_map(|(_, _, change)| {
                if let LayerChange::AddTypes(types) = change {
                    Some(LayerChange::AddTypes(types))
                } else if let LayerChange::AddSubtype(subtype) = change {
                    Some(LayerChange::AddSubtype(subtype))
                } else {
                    None
                }
            })
    }

    /// Keywords that resolved effects have given to the spell in `slot`
    /// ([`State::start_layer_on_spell`], see [CR 613.1f]): "Layer 6: Ability-adding effects,
    /// keyword counters, ability-removing effects, and effects that say an object can’t have
    /// an ability are applied."
    ///
    /// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
    #[cold]
    #[inline(never)]
    pub(crate) fn spell_keywords(&self, slot: L::Slot) -> vellum_card::Keywords {
        let spell = self.object_ref(slot);
        self.layer_effects()
            .filter(|(_, on, _)| *on == crate::effects::Permanents::One(spell))
            .fold(vellum_card::Keywords::NONE, |acc, (_, _, change)| {
                if let LayerChange::AddKeywords(keys) = change {
                    acc.union(keys)
                } else {
                    acc
                }
            })
    }
}
