// Generated from the card store by `just card header`: notes go below the end marker.
//! Grub's Command {3}{B}{R}
//! Kindred Sorcery — Goblin
//!
//! Choose two —
//! • Create a token that's a copy of target Goblin you control.
//! • Creatures target player controls get +1/+1 and gain haste until end of turn.
//! • Destroy target artifact or creature.
//! • Target player mills five cards, then puts each Goblin card milled this way into their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrubsCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &create_copy(you(), target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Goblin),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
            Mode::new(
                &modify(
                    permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                    &[
                        Modification::ModifyPt(1, 1),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                )],
            ),
            Mode::new(
                &sequence(&[
                    Effect::Mill {
                        player: target_player(),
                        count: Amount::Fixed(5),
                    },
                    return_to_hand(matching(
                        &Objects::Milled,
                        Filter::All(&[
                            Filter::Subtype(Subtype::Goblin),
                            Filter::Owned(&target_player()),
                        ]),
                    )),
                ]),
                &[TargetSpec::player()],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COMMAND: &str = Card::GrubsCommand;
    const PIKER: &str = Card::GoblinPiker;
    const BEARS: &str = Card::GrizzlyBears;
    const P0_BOARD: &[&str] = &[
        Card::Swamp,
        Card::Mountain,
        Card::Swamp,
        Card::Mountain,
        Card::Mountain,
        PIKER,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("target player mills five and keeps only own milled Goblins")
            .interaction(&[PIKER])
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[COMMAND])
            .battlefield(P0, P0_BOARD)
            .battlefield(P1, &[BEARS])
            .library(P1, &[PIKER, BEARS, PIKER, BEARS, BEARS])
            .actions(&[
                ME.casts(COMMAND),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                ME.targets(BEARS),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Hand, PIKER, 2),
                THEM.has(Zone::Graveyard, BEARS, 4),
            ]),
        Scenario::new("copy a Goblin and pump creatures with haste")
            .interaction(&[PIKER])
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[COMMAND])
            .battlefield(P0, P0_BOARD)
            .actions(&[
                ME.casts(COMMAND),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.targets_player(ME),
                Resolve,
                ME.controls(PIKER, 2),
            ]),
    ];
}
