// Generated from the card store by `just card header`: notes go below the end marker.
//! Swat Away {2}{U}{U}
//! Instant
//!
//! This spell costs {2} less to cast if a creature is attacking you.
//! The owner of target spell or creature puts it on their choice of the top or bottom of their
//! library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwatAway
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&exists(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AttackingPlayer(&Players::You),
        ])))),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::SpellOrPermanent,
                Filter::AnyOf(&[Filter::InZone(Zone::Stack), Filter::Types(Types::CREATURE)]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::TopOrBottom)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWAT: &str = Card::SwatAway;
    const BEARS: &str = Card::GrizzlyBears;
    const TREASON: &str = Card::ActOfTreason;
    const SHOCK: &str = Card::Shock;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("bounces a borrowed creature to its owner library")
            .interaction(&[TREASON])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[TREASON, SWAT])
            .battlefield(P1, &[BEARS])
            .library(P1, &[Card::Forest])
            .actions(&[
                ME.casts(TREASON),
                Resolve,
                ME.controls(BEARS, 1),
                ME.casts(SWAT),
                THEM.answers(DecisionKind::YesNo, Pick::No),
                ME.controls(BEARS, 0),
                ME.has(Zone::Library, BEARS, 0),
                THEM.has(Zone::Library, BEARS, 1),
            ]),
        Scenario::new("bounces a live spell on the stack")
            .interaction(&[SHOCK])
            .hand(P0, &[SHOCK])
            .battlefield(P0, &[Card::Mountain])
            .hand(P1, &[SWAT])
            .battlefield(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets_player(THEM),
                THEM.casts(SWAT),
                ME.answers(DecisionKind::YesNo, Pick::No),
                ME.has(Zone::Library, SHOCK, 1),
                THEM.life(20),
            ]),
        Scenario::new("costs two less while a creature is attacking you")
            .battlefield(P0, &[BEARS])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[SWAT])
            .at(1, P0, TurnStep::PrecombatMain)
            .actions(&[
                ME.attacks_with(BEARS),
                THEM.casts(SWAT),
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                ME.has(Zone::Library, BEARS, 1),
            ]),
    ];
}
