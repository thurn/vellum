// Generated from the card store by `just card header`: notes go below the end marker.
//! Detection Tower
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Until end of turn, your opponents and creatures your opponents control with hexproof
//! can be the targets of spells and abilities you control as though they didn't have hexproof.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DetectionTower
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::IgnoreOpponentHexproofFor(creature()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
