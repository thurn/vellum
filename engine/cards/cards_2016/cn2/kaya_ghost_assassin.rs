// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaya, Ghost Assassin {2}{W}{B}
//! Legendary Planeswalker — Kaya, loyalty 5
//!
//! 0: Exile Kaya or up to one target creature. Return that card to the battlefield under its
//! owner's control at the beginning of your next upkeep. You lose 2 life.
//! −1: Each opponent loses 2 life and you gain 2 life.
//! −2: Each opponent discards a card and you draw a card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KayaGhostAssassin
    .abilities(&[
        // Whether to exile Kaya or the targeted creature is chosen as the ability resolves.
        Ability::activated(Cost::loyalty(0))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                choose(
                    you(),
                    Objects::And(&Objects::This, &target()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
                delay_with(3, those()),
                lose_life(you(), 2),
            ])),
        Ability::activated(Cost::loyalty(-1)).effect(&sequence(&[
            lose_life(each_opponent(), 2),
            gain_life(you(), 2),
        ])),
        Ability::activated(Cost::loyalty(-2))
            .effect(&sequence(&[discard(each_opponent(), 1), draw(you(), 1)])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::And]),
        Wording::of(2).says_you().joined(&[Join::And]),
    ])
    .card();
