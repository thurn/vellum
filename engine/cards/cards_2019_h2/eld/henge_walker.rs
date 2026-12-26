// Generated from the card store by `just card header`: notes go below the end marker.
//! Henge Walker {3}
//! Artifact Creature — Golem, 2/2
//!
//! Adamant — If at least three mana of the same color was spent to cast this spell, this creature
//! enters with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ADAMANT: Condition = Condition::Any(&[
        Condition::SpentMana(mana("{W}{W}{W}")),
        Condition::SpentMana(mana("{U}{U}{U}")),
        Condition::SpentMana(mana("{B}{B}{B}")),
        Condition::SpentMana(mana("{R}{R}{R}")),
        Condition::SpentMana(mana("{G}{G}{G}")),
    ]);

pub static CARD: CardDef = Printed::HengeWalker
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&ADAMANT)])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Adamant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
