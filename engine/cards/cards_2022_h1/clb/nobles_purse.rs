// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble's Purse {2}
//! Artifact
//!
//! This artifact enters tapped and with three coin counters on it.
//! {T}, Remove a coin counter from this artifact: Create a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::NoblesPurse
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Coin,
            &Amount::Fixed(3),
        ))
        .in_paragraph_before(),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Coin),
        ]))
        .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&TREASURE]);
