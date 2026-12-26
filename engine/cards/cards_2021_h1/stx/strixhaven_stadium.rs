// Generated from the card store by `just card header`: notes go below the end marker.
//! Strixhaven Stadium {3}
//! Artifact
//!
//! {T}: Add {C}. Put a point counter on this artifact.
//! Whenever a creature deals combat damage to you, remove a point counter from this artifact.
//! Whenever a creature you control deals combat damage to an opponent, put a point counter on this
//! artifact. Then if it has ten or more point counters on it, remove them all and that player loses
//! the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::StrixhavenStadium
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Colorless)),
                add_counters(this(), CounterKind::Point, 1),
            ]),
        ),
        Ability::triggered(&Trigger::deals_damage_to(
            Subject::A(Filter::Types(Types::CREATURE)),
            Players::You,
            true,
        ))
        .effect(&remove_counters(this(), CounterKind::Point, 1)),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                Dealing::Combat,
                DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .effect(&sequence(&[
            add_counters(this(), CounterKind::Point, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(this(), CounterKind::Point),
                    Comparison::AtLeast,
                    Amount::Fixed(10),
                ),
                &sequence(&[remove_all_counters(this()), lose_game(that_player())]),
            ),
        ])),
    ])
    .card();
