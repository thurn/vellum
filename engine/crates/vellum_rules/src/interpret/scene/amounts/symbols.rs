//! The mana symbols that a resolving spell or ability with chroma counts
//! ([`vellum_card::Amount::ManaSymbols`]).
//!
//! Implements: none. Chroma is an ability word, which has no rule of its own (see CR 207.2c).

use vellum_card::mana::devotion_symbols;
use vellum_card::{Colors, ManaCost, Objects};

use super::{Layout, Scene};
use crate::query::Copiable;

impl<L: Layout> Scene<'_, L> {
    /// The mana symbols of `colors` in the mana costs of `objects`, each token of a stack counted.
    /// A mana cost is a copiable value (see CR 707.2), so a token that is a copy has the one it
    /// copied. What a cost took and the source are read as they last were once they have left (see CR 608.2h): Fiery Bombardment's "the number of red mana
    /// symbols in the sacrificed creature's mana cost". So is what the ability triggered on, as a
    /// spell that was countered before Namor the Sub-Mariner's ability resolved.
    #[cold]
    #[inline(never)]
    pub(super) fn mana_symbols(&self, objects: Objects, colors: Colors) -> i64 {
        let colors = self.words().colors_of(colors);
        let of = |values: Copiable<L>| -> i64 {
            i64::from(devotion_symbols(values.mana_cost(self.t), colors))
        };
        if matches!(objects, Objects::Paid(_)) && self.paid_gone() {
            return self.departed_paid(|row| of(row.copiable));
        }
        if let Some(row) = self.of_what_left_for_the_graveyard(objects) {
            return of(row.copiable);
        }
        if objects == Objects::TriggeredOn && self.triggered_on().is_none() {
            return self.departed_triggered_on_copiable().map_or(0, of);
        }
        if objects == Objects::This && self.objects(objects).is_empty() {
            return self.departed_this(|row| of(row.copiable));
        }
        self.total(
            objects,
            |scene, slot| of(scene.s.copiable(slot)),
            |known| known.copiable.map_or(0, of),
        )
    }

    /// The generic mana in the mana cost of the spell the ability triggered on, each {X} counting
    /// as the number announced for it (see [CR 107.4b]): "Numerical symbols (such as {1}) and
    /// variable symbols (such as {X}) represent generic mana in costs." The mana cost is the
    /// spell's own, whatever was paid (see [CR 202.1]), and is read as it last was once the spell
    /// has left the stack (see CR 608.2h).
    ///
    /// [CR 107.4b]: https://yawgatog.com/resources/magic-rules/#R1074b
    /// [CR 202.1]: https://yawgatog.com/resources/magic-rules/#R2021
    #[cold]
    #[inline(never)]
    pub(super) fn generic_in_triggering_cost(&self) -> i64 {
        let values = match self.triggered_on() {
            Some(spell) => Some(self.s.copiable(spell.slot)),
            None => self.departed_triggered_on_copiable(),
        };
        let cost = values.map_or(ManaCost::NONE, |values| values.mana_cost(self.t));
        let announced = i64::from(cost.x).saturating_mul(self.triggering_spells_x());
        i64::from(cost.generic).saturating_add(announced)
    }
}
