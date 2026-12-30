// Generated from the card store by `just card header`: notes go below the end marker.
//! Echo Storm {3}{U}{U}
//! Sorcery
//!
//! When you cast this spell, copy it for each time you've cast your commander from the command zone
//! this game. You may choose new targets for the copies.
//! Create a token that's a copy of target artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoStorm
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&copy_spell_times(
                this(),
                Amount::CommanderCasts(Players::You),
            )),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&create_copy(you(), target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("casts of both commanders each copy the sorcery")
                .format(GameFormat::Commander)
                .interaction(&[Card::Crawlspace])
                .command_zone(P0, &[Prop::Vanilla, Prop::GreenCreature])
                .command_zone(P1, &[Prop::Flier])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Plains,
                        Card::Plains,
                        Card::Swamp,
                        Card::Mountain,
                    ],
                )
                .battlefield(P1, &[Card::Crawlspace])
                .hand(P0, &[Card::EchoStorm])
                .actions(&[
                    ME.casts(Prop::Vanilla),
                    Resolve,
                    ME.casts(Prop::GreenCreature),
                    Resolve,
                    ME.casts(Card::EchoStorm),
                    Resolve,
                    Resolve,
                    Resolve,
                    Resolve,
                    ME.controls(Card::Crawlspace, 3),
                ]),
        ];
}
