// Generated from the card store by `just card header`: notes go below the end marker.
//! Platypus-Bear {1}{G/U}
//! Creature — Platypus Bear, 2/3
//!
//! Defender
//! When this creature enters, mill two cards. (Put the top two cards of your library into your
//! graveyard.)
//! As long as there is a Lesson card in your graveyard, this creature can attack as though it
//! didn't have defender.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlatypusBear
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        when_enters(&mill(you(), 2)),
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Subtype(Subtype::Lesson),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();
