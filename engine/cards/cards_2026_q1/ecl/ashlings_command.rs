// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashling's Command {3}{U}{R}
//! Kindred Instant — Elemental
//!
//! Choose two —
//! • Create a token that's a copy of target Elemental you control.
//! • Target player draws two cards.
//! • Ashling's Command deals 2 damage to each creature target player controls.
//! • Target player creates two Treasure tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TREASURE: CardDef = Token::TreasureToken.card();

pub static CARD: CardDef = Printed::AshlingsCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &create_copy(you(), target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Elemental),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
            Mode::new(&draw(target_player(), 2), &[TargetSpec::player()]),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(permanents_controlled_by(
                        &target_player(),
                        Filter::Types(Types::CREATURE),
                    )),
                    amount: Amount::Fixed(2),
                },
                &[TargetSpec::player()],
            ),
            Mode::new(
                &create_tokens(target_player(), &TREASURE, 2),
                &[TargetSpec::player()],
            ),
        ],
    ))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ashling's Command repeats the same player target across two modes")
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Mountain,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::AshlingsCommand])
                .library(P0, &[Card::Plains, Card::Plains])
                .actions(&[
                    ME.casts(Card::AshlingsCommand),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                    ME.targets_player(ME),
                    ME.targets_player(ME),
                    Resolve,
                    ME.has(Zone::Hand, Card::Plains, 2),
                    ME.controls(Token::TreasureToken.name, 2),
                ]),
        ];
}
