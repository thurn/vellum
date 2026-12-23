// Generated from the card store by `just card header`: notes go below the end marker.
//! Traitorous Instinct {3}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. Until end of turn, it
//! gets +2/+0 and gains haste.
// End of the generated card header.
// Phase draft ef7fc2353eb4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraitorousInstinct
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
