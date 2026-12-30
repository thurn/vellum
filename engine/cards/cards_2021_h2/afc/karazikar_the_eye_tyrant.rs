// Generated from the card store by `just card header`: notes go below the end marker.
//! Karazikar, the Eye Tyrant {3}{B}{R}
//! Legendary Creature — Beholder, 5/5
//!
//! Whenever you attack a player, tap target creature that player controls and goad it. (Until your
//! next turn, that creature attacks each combat if able and attacks a player other than you if
//! able.)
//! Whenever an opponent attacks another one of your opponents, you and the attacking player each
//! draw a card and lose 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOU_ATTACK_A_PLAYER: Trigger =
    Trigger::attack_with(Players::You, Filter::Any, Declared::ANY.at_player());

const AN_OPPONENT_ATTACKS_ANOTHER: Trigger = Trigger::attack_with(
    Players::EachOpponent,
    Filter::Any,
    Declared::ANY.at_an_opponent(),
);

pub static CARD: CardDef = Printed::KarazikarTheEyeTyrant
    .abilities(&[
        Ability::triggered(&YOU_ATTACK_A_PLAYER)
            .target(&TargetSpec::creature().that_player_controls())
            .effect(&sequence(&[Effect::Tap(target()), goad(target())])),
        Ability::triggered(&AN_OPPONENT_ATTACKS_ANOTHER).effect(&sequence(&[
            draw(Players::YouAnd(&ATTACKING_PLAYER), 1),
            lose_life(Players::YouAnd(&ATTACKING_PLAYER), 1),
        ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();
