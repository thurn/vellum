// Generated from the card store by `just card header`: notes go below the end marker.
//! Portent of Betrayal {3}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft b16c5f0c917e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PortentOfBetrayal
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
            scry(you(), 1),
        ]))])
    .card();
