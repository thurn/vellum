// Generated from the card store by `just card header`: notes go below the end marker.
//! Doorkeeper {1}{U}
//! Creature — Homunculus, 0/4
//!
//! Defender
//! {2}{U}, {T}: Target player mills X cards, where X is the number of creatures you control with
//! defender.
// End of the generated card header.
// Provisional (unread 9142c62f8518, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Doorkeeper
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .where_x()
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Keywords(Keywords::DEFENDER),
                ]))),
            }),
    ])
    .card();
