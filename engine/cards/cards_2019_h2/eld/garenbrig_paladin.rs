// Generated from the card store by `just card header`: notes go below the end marker.
//! Garenbrig Paladin {4}{G}
//! Creature — Giant Knight, 4/4
//!
//! Adamant — If at least three green mana was spent to cast this spell, this creature enters with a
//! +1/+1 counter on it.
//! This creature can't be blocked by creatures with power 2 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GarenbrigPaladin
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::SpentMana(mana("{G}{G}{G}"))),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Adamant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
