// Generated from the card store by `just card header`: notes go below the end marker.
//! Patriot, Shield Wielder {1}{W}
//! Legendary Creature — Human Hero, 2/2
//!
//! {2}, {T}: Another target creature you control gets +2/+0 and gains hexproof until end of turn.
//! (It can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (unread 82c6abb8fe02, rulings, ui): `just set debt` says what is left to settle.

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
