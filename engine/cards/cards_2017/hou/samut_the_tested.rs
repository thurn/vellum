// Generated from the card store by `just card header`: notes go below the end marker.
//! Samut, the Tested {2}{R}{G}
//! Legendary Planeswalker — Samut, loyalty 4
//!
//! +1: Up to one target creature gains double strike until end of turn.
//! −2: Samut deals 2 damage divided as you choose among one or two targets.
//! −7: Search your library for up to two creature and/or planeswalker cards, put them onto the
//! battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 68f6b9fac7da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamutTheTested
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::any_target().range(1, 2))
            .effect(&deal_divided(2)),
        Ability::activated(Cost::loyalty(-7)).effect(&Effect::Search {
            player: Players::You,
            filter: Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
            count: Amount::Fixed(2),
            found: Found::OntoBattlefield,
        }),
    ])
    .card();
