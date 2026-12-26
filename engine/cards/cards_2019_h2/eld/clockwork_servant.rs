// Generated from the card store by `just card header`: notes go below the end marker.
//! Clockwork Servant {3}
//! Artifact Creature — Gnome, 2/3
//!
//! Adamant — When this creature enters, if at least three mana of the same color was spent to cast
//! it, draw a card.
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

pub static CARD: CardDef = Printed::ClockworkServant
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&ADAMANT)
        .effect(&draw(you(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Adamant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
