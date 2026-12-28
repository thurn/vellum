// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiate {3}{R}{R}
//! Instant
//!
//! Choose target instant or sorcery spell that targets only a single permanent or player. Copy that
//! spell for each other permanent or player the spell could target. Each copy targets a different
//! one of those permanents and players.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A single permanent or player" (see CR 115.9c).
const PERMANENT_OR_PLAYER: Recipients = Recipients::Both(each_player(), permanents(Filter::Any));

pub static CARD: CardDef = Printed::Radiate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[
                instant_or_sorcery(),
                Filter::Targets {
                    what: &PERMANENT_OR_PLAYER,
                    only: true,
                },
            ]),
        ))
        .effect(&Effect::OnStack(StackEffect::CopyForEachPermanentOrPlayer(
            target(),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RADIATE: &str = Card::Radiate;
    const GROWTH: &str = Card::Battlegrowth;

    pub const SCENARIOS: &[Scenario] = &[
        // Only creatures are legal for the spell, so neither a player nor a land gets a copy.
        Scenario::new("Radiate copies a spell for the one other creature it could target")
            .interaction(&[GROWTH])
            .battlefield(
                P0,
                &[
                    Prop::GreenCreature,
                    Card::Forest,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[GROWTH, RADIATE])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(GROWTH),
                ME.targets(Prop::GreenCreature),
                ME.casts(RADIATE),
                Resolve,
                stack(2),
                Resolve,
                THEM.counters(Prop::GreenWhiteCreature, CounterKind::PlusOne, 1),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 0),
                Resolve,
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 1),
            ]),
    ];
}
