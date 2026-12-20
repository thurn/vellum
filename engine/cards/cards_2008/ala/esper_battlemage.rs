// Generated from the card store by `just card header`: notes go below the end marker.
//! Esper Battlemage {2}{U}
//! Artifact Creature — Human Wizard, 2/2
//!
//! {W}, {T}: Prevent the next 2 damage that would be dealt to you this turn.
//! {B}, {T}: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 36d4215e3e53: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EsperBattlemage
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .effect(&prevent_next_damage(Recipients::Players(you()), 2)),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
