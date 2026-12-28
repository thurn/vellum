// Generated from the card store by `just card header`: notes go below the end marker.
//! Overeager Apprentice {2}{B}
//! Creature — Human Minion, 1/2
//!
//! Discard a card, Sacrifice this creature: Add {B}{B}{B}.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OvereagerApprentice
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::discard(Filter::Any), CostPart::SACRIFICE]),
        ManaSet::of(ManaColor::Black, 3),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const APPRENTICE: &str = Card::OvereagerApprentice;

    pub const SCENARIOS: &[Scenario] = &[
        // A mana ability: the card and the Apprentice are both in the graveyard at once.
        Scenario::new("discards a card and is sacrificed for mana")
            .battlefield(P0, &[APPRENTICE])
            .hand(P0, &[Card::Swamp])
            .actions(&[
                ME.activates(APPRENTICE, 0),
                ME.has(Zone::Graveyard, APPRENTICE, 1),
                ME.has(Zone::Graveyard, Card::Swamp, 1),
            ]),
    ];
}
