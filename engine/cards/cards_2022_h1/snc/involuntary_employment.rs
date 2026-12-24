// Generated from the card store by `just card header`: notes go below the end marker.
//! Involuntary Employment {3}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one
//! mana of any color.")
// End of the generated card header.
// Provisional (unread dd007356174b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::InvoluntaryEmployment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &TREASURE, 1),
        ]))])
    .card()
    .creating(&[&TREASURE]);
