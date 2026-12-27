// Generated from the card store by `just card header`: notes go below the end marker.
//! Atarka's Command {R}{G}
//! Instant
//!
//! Choose two —
//! • Your opponents can't gain life this turn.
//! • Atarka's Command deals 3 damage to each opponent.
//! • You may put a land card from your hand onto the battlefield.
//! • Creatures you control get +1/+1 and gain reach until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtarkasCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &cant_gain_life(Players::EachOpponent, Duration::EndOfTurn),
                &[],
            ),
            Mode::new(&deal_damage_to(Players::EachOpponent, 3), &[]),
            Mode::new(
                &sequence(&[
                    may_choose_hidden(
                        you(),
                        cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]),
                &[],
            ),
            Mode::new(
                &modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::REACH),
                    ],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
