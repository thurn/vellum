// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Jackals {B}
//! Enchantment
//!
//! When an opponent has 10 or less life, if this permanent is an enchantment, it becomes a 3/2
//! Jackal creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent has 10 or less life": the least life among them is that low.
const OPPONENT_AT_TEN_OR_LESS: Condition = Condition::Compare(
    Amount::Fewest(Players::EachOpponent, &Amount::Life(Players::You)),
    Comparison::AtMost,
    Amount::Fixed(10),
);

pub static CARD: CardDef = Printed::LurkingJackals
    .abilities(&[
        Ability::triggered(&Trigger::state(&OPPONENT_AT_TEN_OR_LESS))
            .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
            .effect(&modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(2)),
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Jackal),
                ],
                Duration::Indefinite,
            )),
    ])
    .card();
