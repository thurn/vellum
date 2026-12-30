// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigardian Zealot {4}{G}
//! Creature — Human Cleric, 3/3
//!
//! At the beginning of combat on your turn, choose any number of creatures with different powers.
//! Each of them gets +X/+X and gains vigilance until end of turn, where X is this creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Quality;

pub static CARD: CardDef = Printed::SigardianZealot
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                choose_distinct(
                    you(),
                    permanents(creature()),
                    Quality::Power,
                    Prompt::new(Purpose::Choose),
                ),
                modify(
                    those(),
                    &[
                        Modification::plus_pt_by(
                            &Amount::Power(Objects::This),
                            &Amount::Power(Objects::This),
                        ),
                        Modification::AddKeywords(Keywords::VIGILANCE),
                    ],
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ZEALOT: &str = Card::SigardianZealot;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("two Zealots each give their own power to the same creature")
                .battlefield(P0, &[Card::GrizzlyBears, ZEALOT, ZEALOT])
                .actions(&[
                    ME.picks_up_to(Card::GrizzlyBears),
                    ME.done_picking(),
                    ME.picks_up_to(Card::GrizzlyBears),
                    ME.done_picking(),
                    ME.pt(Card::GrizzlyBears, 8, 8),
                ]),
        ];
}
