// Generated from the card store by `just card header`: notes go below the end marker.
//! Nighthaze {B}
//! Sorcery
//!
//! Target creature gains swampwalk until end of turn. (It can't be blocked as long as defending
//! player controls a Swamp.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread 91139a9a8cc2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nighthaze
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::SWAMPWALK)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
