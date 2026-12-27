// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunken Hope {3}{U}{U}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player returns a creature they control to its
//! owner's hand.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunkenHope
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                choose(
                    that_player(),
                    cards_in(
                        Zone::Battlefield,
                        &Players::ThatPlayer,
                        Filter::Types(Types::CREATURE),
                    ),
                    Prompt::new(Purpose::ReturnToHandCost)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOPE: &str = Card::SunkenHope;
    const BEARS: &str = Card::BalduvianBears;

    pub const SCENARIOS: &[Scenario] = &[
        // Each upkeep, only the player whose upkeep it is returns one of their own creatures.
        Scenario::new("Sunken Hope returns a creature of the player whose upkeep it is")
            .battlefield(P0, &[HOPE, BEARS, Prop::Vanilla])
            .battlefield(P1, &[Prop::Flier, Prop::Vanilla])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.picks(Prop::Flier),
                THEM.has(Zone::Hand, Prop::Flier, 1),
                THEM.controls(Prop::Vanilla, 1),
                ME.controls(BEARS, 1),
                ME.controls(Prop::Vanilla, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.picks(BEARS),
                ME.has(Zone::Hand, BEARS, 1),
                ME.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
