// Generated from the card store by `just card header`: notes go below the end marker.
//! Patriot, Shield Wielder {1}{W}
//! Legendary Creature — Human Hero, 2/2
//!
//! {2}, {T}: Another target creature you control gets +2/+0 and gains hexproof until end of turn.
//! (It can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Phase draft 82c6abb8fe02: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatriotShieldWielder
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::HEXPROOF),
                ],
                Duration::EndOfTurn,
            ))],
    )
    .card();
