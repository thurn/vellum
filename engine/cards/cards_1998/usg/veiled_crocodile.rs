// Generated from the card store by `just card header`: notes go below the end marker.
//! Veiled Crocodile {2}{U}
//! Enchantment
//!
//! When a player has no cards in hand, if this permanent is an enchantment, it becomes a 4/4
//! Crocodile creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A player has no cards in hand": the fewest cards in any player's hand is none.
const EMPTY_HAND: Condition = Condition::Compare(
    Amount::Fewest(Players::EachPlayer, &Amount::Count(&hand_of(&Players::You))),
    Comparison::AtMost,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::VeiledCrocodile
    .abilities(&[Ability::triggered(&Trigger::state(&EMPTY_HAND))
        .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
        .effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::SetTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Crocodile),
            ],
            Duration::Indefinite,
        ))])
    .card();
