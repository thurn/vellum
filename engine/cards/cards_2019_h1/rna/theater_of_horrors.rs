// Generated from the card store by `just card header`: notes go below the end marker.
//! Theater of Horrors {1}{B}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, exile the top card of your library.
//! During your turn, if an opponent lost life this turn, you may play lands and cast spells from
//! among cards exiled with this enchantment.
//! {3}{R}: This enchantment deals 1 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheaterOfHorrors
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&exile_linked(top_of_library(&Players::You, 1))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastExiledWithThis {
                flash: false,
                any_mana: false,
                lands: true,
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .only_if(&Condition::All(&[
            Condition::TurnOf(Players::You),
            Condition::LostLifeThisTurn(Players::EachOpponent),
        ])),
        Ability::activated(Cost::mana(mana("{3}{R}")))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
