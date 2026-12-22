// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Stone Spirit {4}{R}{R}
//! Creature — Elemental Spirit, 4/4
//!
//! This creature can't be blocked by creatures with flying.
//! {2}{R}: Until end of turn, target creature gets +0/+2 and gains "{R}: This creature gets +1/+0
//! until end of turn."
// End of the generated card header.
// Phase draft 4d394713d5b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreaterStoneSpirit
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Keywords(Keywords::FLYING)),
        )),
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(0, 2), Modification::grant(0)],
                Duration::EndOfTurn,
            )),
    ])
    .grants(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
