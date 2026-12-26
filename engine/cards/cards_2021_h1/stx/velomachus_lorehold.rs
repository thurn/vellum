// Generated from the card store by `just card header`: notes go below the end marker.
//! Velomachus Lorehold {5}{R}{W}
//! Legendary Creature — Elder Dragon, 5/5
//!
//! Flying, vigilance, haste
//! Whenever Velomachus Lorehold attacks, look at the top seven cards of your library. You may cast
//! an instant or sorcery spell with mana value less than or equal to Velomachus Lorehold's power
//! from among them without paying its mana cost. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_A_SPELL: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[
        instant_or_sorcery(),
        Filter::stat(
            Stat::ManaValue,
            Comparison::AtMost,
            StatValue::Amount(&Amount::Power(Objects::This)),
        ),
    ]),
    to: PutTo::Exile,
    different: None,
};

pub static CARD: CardDef = Printed::VelomachusLorehold
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[whenever_attacks(&sequence(&[
        dig_looking(
            you(),
            Amount::Fixed(7),
            Taken::Choose(&EXILE_A_SPELL),
            LibraryRest::Bottom(LibraryOrder::Random),
        ),
        may_cast_free(you(), those()),
    ]))])
    .card();
