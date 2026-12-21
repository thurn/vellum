// Generated from the card store by `just card header`: notes go below the end marker.
//! Cave People {1}{R}{R}
//! Creature — Human, 1/4
//!
//! Whenever this creature attacks, it gets +1/-2 until end of turn.
//! {1}{R}{R}, {T}: Target creature gains mountainwalk until end of turn. (It can't be blocked as
//! long as defending player controls a Mountain.)
// End of the generated card header.
// Phase draft f5d85590993e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavePeople
    .abilities(&[
        whenever_attacks(&modify(
            this(),
            &[Modification::ModifyPt(1, -2)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{1}{R}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::MOUNTAINWALK)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
