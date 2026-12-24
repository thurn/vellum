// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectacular Pileup {3}{W}{W}
//! Sorcery
//!
//! All creatures and Vehicles lose indestructible until end of turn, then destroy all creatures and
//! Vehicles.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All creatures and Vehicles."
const WRECKS: Objects = permanents(Filter::AnyOf(&[
    creature(),
    Filter::Subtype(Subtype::Vehicle),
]));

pub static CARD: CardDef = Printed::SpectacularPileup
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            modify(
                WRECKS,
                &[Modification::LoseKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            destroy(WRECKS),
        ])),
        Ability::cycling(mana("{2}")),
    ])
    .card();
