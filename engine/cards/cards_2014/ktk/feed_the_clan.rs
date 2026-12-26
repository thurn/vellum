// Generated from the card store by `just card header`: notes go below the end marker.
//! Feed the Clan {1}{G}
//! Instant
//!
//! You gain 5 life.
//! Ferocious — You gain 10 life instead if you control a creature with power 4 or greater.
// End of the generated card header.
// Provisional (unread 834bb182caf9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeedTheClan
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                power_at_least(4),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &gain_life(you(), 10),
        &gain_life(you(), 5),
    ))])
    .flavor_words(&[FlavorWord::instead_last(0, "Ferocious")])
    .card();
