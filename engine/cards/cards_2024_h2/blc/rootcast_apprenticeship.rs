// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootcast Apprenticeship {3}{G}
//! Sorcery
//!
//! Choose three. You may choose the same mode more than once.
//! • Put two +1/+1 counters on target creature.
//! • Create a token that's a copy of target token you control.
//! • Target player creates a 1/1 green Squirrel creature token.
//! • Target opponent sacrifices a nontoken artifact of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::RootcastApprenticeship
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(3),
            &[
                Mode::new(
                    &add_counters(target(), CounterKind::PlusOne, 2),
                    &[TargetSpec::creature()],
                ),
                Mode::new(
                    &create_copy(you(), target()),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[Filter::Token, yours()]),
                    )],
                ),
                Mode::new(
                    &create_tokens(target_player(), &SQUIRREL, 1),
                    &[TargetSpec::player()],
                ),
                Mode::new(
                    &sacrifice_chosen(
                        target_player(),
                        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Not(&Filter::Token)]),
                        1,
                    ),
                    &[TargetSpec::opponent()],
                ),
            ],
        )
        .repeating(),
    )])
    .card()
    .creating(&[&SQUIRREL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROOTCAST: &str = Card::RootcastApprenticeship;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Rootcast Apprenticeship keeps a target for each repeat of a mode")
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Prop::Vanilla,
                    ],
                )
                .battlefield(P1, &[Prop::GreenCreature])
                .hand(P0, &[ROOTCAST])
                .actions(&[
                    ME.casts(ROOTCAST),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                    ME.targets(Prop::Vanilla),
                    ME.targets(Prop::GreenCreature),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.pt(Prop::Vanilla, 4, 3),
                    THEM.pt(Prop::GreenCreature, 4, 4),
                ]),
        ];
}
