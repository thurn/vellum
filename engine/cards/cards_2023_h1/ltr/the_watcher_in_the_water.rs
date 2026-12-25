// Generated from the card store by `just card header`: notes go below the end marker.
//! The Watcher in the Water {3}{U}{U}
//! Legendary Creature — Kraken, 9/9
//!
//! The Watcher in the Water enters tapped with nine stun counters on it. (If a permanent with a
//! stun counter would become untapped, remove one from it instead.)
//! Whenever you draw a card during an opponent's turn, create a 1/1 blue Tentacle creature token.
//! Whenever a Tentacle you control dies, untap up to one target Kraken and put a stun counter on up
//! to one target nonland permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static TENTACLE: CardDef = Token::TentacleToken.card();

const DRAWN: Trigger = Trigger::draws(Players::You);

const TENTACLE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Tentacle),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TheWatcherInTheWater
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Stun,
            &Amount::Fixed(9),
        ))
        .in_paragraph_before(),
        DRAWN
            .while_(&Condition::TurnOf(Players::EachOpponent))
            .effect(&create_tokens(you(), &TENTACLE, 1)),
        Ability::triggered(&TENTACLE_DIES)
            .targeting(&[
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Subtype(Subtype::Kraken)),
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                ),
            ])
            .effect(&sequence(&[
                Effect::Untap(target()),
                add_counters(nth_target(1), CounterKind::Stun, 1),
            ])),
    ])
    .card()
    .creating(&[&TENTACLE]);
