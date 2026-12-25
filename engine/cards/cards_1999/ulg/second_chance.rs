// Generated from the card store by `just card header`: notes go below the end marker.
//! Second Chance {2}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, if you have 5 or less life, sacrifice this enchantment and take
//! an extra turn after this one.
// End of the generated card header.
// Provisional (unread ca5ed216ef04, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecondChance
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtMost,
                Amount::Fixed(5),
            ))
            .effect(&sequence(&[sacrifice(this()), extra_turn(you())])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
