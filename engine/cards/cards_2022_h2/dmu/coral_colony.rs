// Generated from the card store by `just card header`: notes go below the end marker.
//! Coral Colony {1}{U}
//! Creature — Wall, 1/4
//!
//! Defender
//! {1}{U}, {T}: Target player mills X cards, where X is the number of creatures you control with
//! defender. (To mill a card, a player puts the top card of their library into their graveyard.)
// End of the generated card header.
// Provisional (unread bb0fffa09fff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoralColony
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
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
