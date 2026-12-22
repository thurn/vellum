// Generated from the card store by `just card header`: notes go below the end marker.
//! Virulent Swipe {B}
//! Instant
//!
//! Target creature gets +2/+0 and gains deathtouch until end of turn.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Phase draft 504a656a0b23: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VirulentSwipe
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::DEATHTOUCH),
                ],
                Duration::EndOfTurn,
            )),
        Ability::rebound(),
    ])
    .card();
