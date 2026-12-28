// Generated from the card store by `just card header`: notes go below the end marker.
//! Circu, Dimir Lobotomist {2}{U}{B}
//! Legendary Creature — Human Wizard, 2/3
//!
//! Whenever you cast a blue spell, exile the top card of target player's library.
//! Whenever you cast a black spell, exile the top card of target player's library.
//! Your opponents can't cast spells with the same name as a card exiled with Circu.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILE_TOP: Effect = exile_linked(top_of_library(&target_player(), 1));

pub static CARD: CardDef = Printed::CircuDimirLobotomist
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .target(&TargetSpec::player())
            .effect(&EXILE_TOP),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLACK)))
            .target(&TargetSpec::player())
            .effect(&EXILE_TOP),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastNamed(Named::ExiledWithThis),
            when: When::Never,
        }),
    ])
    .card();
