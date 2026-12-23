// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Infusion {1}{B}
//! Sorcery
//!
//! Put two +1/+1 counters on target creature. It gains lifelink until end of turn.
// End of the generated card header.
// Phase draft f637b5b59230: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceInfusion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
