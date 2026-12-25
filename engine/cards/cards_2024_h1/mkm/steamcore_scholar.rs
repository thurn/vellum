// Generated from the card store by `just card header`: notes go below the end marker.
//! Steamcore Scholar {2}{U}
//! Creature — Weird Detective, 2/2
//!
//! Flying, vigilance
//! When this creature enters, draw two cards. Then discard two cards unless you discard an instant
//! or sorcery card or a creature card with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An instant or sorcery card or a creature card with flying."
const KEPT_BY: Filter = Filter::AnyOf(&[
    instant_or_sorcery(),
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Keywords(Keywords::FLYING),
    ]),
]);

pub static CARD: CardDef = Printed::SteamcoreScholar
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 2),
        unless(
            &discard(you(), 2),
            you(),
            Cost::part(&CostPart::discard(KEPT_BY)),
        ),
    ]))])
    .card();
