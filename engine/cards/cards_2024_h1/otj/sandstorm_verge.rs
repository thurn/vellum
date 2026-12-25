// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandstorm Verge
//! Land — Desert
//!
//! {T}: Add {C}.
//! {3}, {T}: Target creature can't block this turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandstormVerge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
