//! The characteristics of an object wherever it is: its mana value, power and toughness,
//! colors, type line and keywords.
//!
//! Implements: none. [`crate::query`] declares the rules these read.

use vellum_card::{Colors, FaceIx, Keywords, Subtype, Supertypes, Types, Zone};

use crate::layout::{Layout, UnsignedNumber as _};
use crate::object::Flag;
use crate::query::spell_mana_value;
use crate::state::State;
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
    /// The mana value of the object in `slot` ([CR 202.3]): "The mana value of an object is a
    /// number equal to the total amount of mana in its mana cost, regardless of color." A spell
    /// counts its X ([CR 202.3e]): "X is treated as the number chosen for it while the object is on
    /// the stack."
    ///
    /// Under [CR 712.6d], a nonmodal double-faced permanent with its back face up "has only the
    /// characteristics of its back face. However, its mana value is calculated using the mana cost
    /// of its front face. If a permanent is copying the back face of a nonmodal double-faced
    /// permanent (even if the object representing that copy is itself a double-faced permanent),
    /// the mana value of that permanent is 0." A token with a double-faced card's faces also
    /// copies the back face when it has it up (see [CR 707.8a]). A face-down permanent has no mana
    /// cost (see CR 708.2a), so 0, as is a copy made "except it has no mana cost"
    /// ([`Copiable::lacks_mana_cost`]).
    ///
    /// [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    /// [CR 712.6d]: https://yawgatog.com/resources/magic-rules/#R7126d
    /// [CR 707.8a]: https://yawgatog.com/resources/magic-rules/#R7078a
    #[inline]
    pub fn mana_value(&self, t: &GameTable, slot: L::Slot) -> u64 {
        let o = self.object(slot);
        if o.zone == Zone::Stack
            && let Some(spell) = self.spell(self.object_ref(slot))
        {
            if let Some(entry) = self.spell_entry(spell) {
                return spell_mana_value(t, entry);
            }
            // A resolving spell has lost its entry, and its row has the X that was announced
            // ([`State::record_resolving_x`]).
            if let Some(row) = self.last_known(spell.into()) {
                return row.mana_value.to_u64();
            }
        }
        if o.flags.has(Flag::Copy) && self.copiable(slot).lacks_mana_cost(t) {
            return 0;
        }
        let definition = t.def(o.card);
        // see CR 709.4b: "A split card’s colors and mana value are determined from its combined
        // mana cost." A spell on the stack used its chosen face above, and a Room on the
        // battlefield has only its unlocked doors' (see CR 709.5), which its face gives.
        if definition.shape.is_split()
            && !matches!(o.zone, Zone::Stack | Zone::Battlefield)
            && !o.face.is_face_down()
        {
            return definition
                .front()
                .cost
                .mana_value_with_x(0)
                .saturating_add(definition.face(FaceIx::BACK).cost.mana_value_with_x(0));
        }
        let up = definition.face(o.face);
        if !up.uses_front_mana_value() {
            up.cost.mana_value_with_x(0)
        } else if o.is_token() || self.has_copied_face(slot) {
            0
        } else if up.is_melded() {
            self.melded_mana_value(t, slot)
        } else {
            definition.front().cost.mana_value_with_x(0)
        }
    }

    /// The mana value of the melded permanent in `slot` (see [CR 713.5c]): "the object represented
    /// by those cards has only the characteristics of the combined back face, and its mana
    /// value is the sum of the mana values of its front faces." Its own card is the one it
    /// really is ([`crate::Memo::Really`]), and the other is under it ([`State::pile`]).
    ///
    /// [CR 713.5c]: https://yawgatog.com/resources/magic-rules/#R7135c
    #[cold]
    #[inline(never)]
    fn melded_mana_value(&self, t: &GameTable, slot: L::Slot) -> u64 {
        let front = |card: L::Card| t.def(card).front().cost.mana_value_with_x(0);
        self.pile(slot)
            .fold(front(self.card_really_is(slot)), |sum, card| {
                sum.saturating_add(front(self.object(card).card))
            })
    }

    /// The power of the object in `slot`: a permanent's after continuous effects (see [CR 613.4]), and
    /// elsewhere its copiable value ([`Copiable::power`]) or what a characteristic-defining
    /// ability defines, which works in every zone ([`crate::query::defined_power`]).
    ///
    /// [CR 613.4]: https://yawgatog.com/resources/magic-rules/#R6134
    #[inline]
    pub fn power(&self, t: &GameTable, slot: L::Slot) -> L::Pt {
        let o = self.object(slot);
        if o.on_battlefield() {
            self.derived(slot).power
        } else {
            self.pt_elsewhere(t, slot).0
        }
    }

    /// The colors of the object in `slot` (see [CR 105.2]): "An object can be one or more of the
    /// five colors, or it can be no color at all." A permanent's are its layer results.
    /// Elsewhere they are those of the face it has there, then the continuous effects that
    /// reach other zones ([`crate::query::zone_characteristics`]), read with one test while there are none.
    ///
    /// [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
    #[inline]
    pub fn colors(&self, t: &GameTable, slot: L::Slot) -> Colors {
        let o = self.object(slot);
        if o.on_battlefield() {
            self.derived(slot).colors
        } else if o.zone() == Zone::Stack && self.keyed.contains(slot) && self.has_layer_effects() {
            self.elsewhere(t, slot).colors
        } else if !self.reaches_elsewhere()
            && t.can_either(
                Capability::OtherZoneCharacteristics,
                Capability::DefinesColor,
            )
        {
            self.colors_without_reach(t, slot)
        } else if !self.reaches_elsewhere() && !o.flags.has(Flag::Copy) {
            self.definition(slot).face(t).colors
        } else if !self.reaches_elsewhere() {
            self.copiable_colors(t, slot)
        } else {
            self.elsewhere(t, slot).colors
        }
    }

    /// The card types of the object in `slot` (see [CR 205.2a]): "The card types are artifact,
    /// battle, conspiracy, creature, dungeon, enchantment, instant, kindred, land, phenomenon,
    /// plane, planeswalker, scheme, sorcery, and vanguard." Read as [`State::colors`] is.
    ///
    /// [CR 205.2a]: https://yawgatog.com/resources/magic-rules/#R2052a
    #[inline]
    pub fn types(&self, t: &GameTable, slot: L::Slot) -> Types {
        let o = self.object(slot);
        if o.on_battlefield() {
            self.derived(slot).types
        } else if !self.reaches_elsewhere() {
            if t.can(Capability::OtherZoneCharacteristics) {
                self.types_without_reach(t, slot)
            } else {
                self.definition(slot).face(t).types
            }
        } else {
            self.elsewhere(t, slot).types
        }
    }

    /// The supertypes of the object in `slot` (see [CR 205.4a]): "An object can have one or more
    /// supertypes." Read as [`State::colors`] is.
    ///
    /// [CR 205.4a]: https://yawgatog.com/resources/magic-rules/#R2054a
    #[inline]
    pub fn supertypes(&self, t: &GameTable, slot: L::Slot) -> Supertypes {
        let o = self.object(slot);
        if o.on_battlefield() {
            self.derived(slot).supertypes
        } else if !self.reaches_elsewhere() {
            if t.can(Capability::OtherZoneCharacteristics) {
                self.copiable(slot).supertypes(t)
            } else {
                self.definition(slot).face(t).supertypes
            }
        } else {
            self.elsewhere(t, slot).supertypes
        }
    }

    /// How many supertypes, card types and subtypes the object in `slot` has together (see
    /// [CR 205.1]): "It contains the card’s card type(s). It also contains the card’s
    /// subtype(s) and supertype(s), if applicable." Of a permanent they are its layer results
    /// (see [CR 613.1d]): "Layer 4: Type-changing effects are applied."
    ///
    /// [CR 205.1]: https://yawgatog.com/resources/magic-rules/#R2051
    /// [CR 613.1d]: https://yawgatog.com/resources/magic-rules/#R6131d
    pub fn type_word_count(&self, t: &GameTable, slot: L::Slot) -> usize {
        let subtypes = if self.object(slot).on_battlefield() {
            self.derived(slot).subtypes
        } else {
            self.copiable(slot).subtypes(t)
        };
        let words = self.types(t, slot).0.count_ones() + self.supertypes(t, slot).0.count_ones();
        words as usize + subtypes.count(t.subtypes())
    }

    /// Whether the object in `slot` has the subtype `subtype` (see [CR 205.3a]): "A card can have
    /// one or more subtypes printed on its type line." Read as [`State::colors`] is.
    ///
    /// [CR 205.3a]: https://yawgatog.com/resources/magic-rules/#R2053a
    #[inline]
    pub fn has_subtype(&self, t: &GameTable, slot: L::Slot, subtype: Subtype) -> bool {
        let o = self.object(slot);
        if o.on_battlefield() {
            self.derived(slot).subtypes.contains(t.subtypes(), subtype)
        } else if !self.reaches_elsewhere() {
            if t.can(Capability::OtherZoneCharacteristics) {
                return self.has_subtype_without_reach(t, slot, subtype);
            }
            let printed = self.definition(slot).face(t).subtypes;
            printed.read(&self.words_of(slot)).contains(subtype)
        } else {
            (self.elsewhere(t, slot).subtypes).contains(t.subtypes(), subtype)
        }
    }

    /// The keyword abilities of the object in `slot` that [`Keywords`] names: a permanent's
    /// after continuous effects (see [CR 613.1f]), and elsewhere those of the face it has there,
    /// including keyword grants that reach other zones. A split card off the stack has
    /// those of both halves (see CR 709.4c), read only in a game with a split card.
    ///
    /// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
    #[inline]
    pub fn keywords(&self, t: &GameTable, slot: L::Slot) -> Keywords {
        let o = self.object(slot);
        if o.on_battlefield() {
            self.derived(slot).keywords
        } else {
            self.keywords_elsewhere(t, slot)
        }
    }

    /// [`State::power`] for toughness.
    #[inline]
    pub fn toughness(&self, t: &GameTable, slot: L::Slot) -> L::Pt {
        let o = self.object(slot);
        if o.on_battlefield() {
            self.derived(slot).toughness
        } else {
            self.pt_elsewhere(t, slot).1
        }
    }
}

impl<L: Layout> crate::last_known::LastKnown<L> {
    /// [`State::type_word_count`] of a permanent that has left, as it last was (see CR 608.2h).
    pub fn type_word_count(&self, t: &GameTable) -> usize {
        let row = &self.derived;
        let words = row.types.0.count_ones() + row.supertypes.0.count_ones();
        words as usize + row.subtypes.count(t.subtypes())
    }
}
