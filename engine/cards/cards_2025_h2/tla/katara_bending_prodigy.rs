// Generated from the card store by `just card header`: notes go below the end marker.
//! Katara, Bending Prodigy {2}{U}
//! Legendary Creature — Human Warrior Ally, 2/3
//!
//! At the beginning of your end step, if Katara is tapped, put a +1/+1 counter on her.
//! Waterbend {6}: Draw a card. (While paying a waterbend cost, you can tap your artifacts and
//! creatures to help. Each one pays for {1}.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KataraBendingProdigy
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(ManaCost::generic(6), &[CostPart::waterbend(6)]))
            .effect(&draw(you(), 1)),
    ])
    .card();
