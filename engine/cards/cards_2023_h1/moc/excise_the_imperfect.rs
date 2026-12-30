// Generated from the card store by `just card header`: notes go below the end marker.
//! Excise the Imperfect {1}{W}{W}
//! Instant
//!
//! Exile target nonland permanent. Its controller incubates X, where X is its mana value. (They
//! create an Incubator token with X +1/+1 counters on it and "{2}: Transform this token." It
//! transforms into a 0/0 Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExciseTheImperfect
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(nonland()))
        .where_x()
        .effect(&sequence(&[
            exile(target()),
            Effect::Keyword(&KeywordEffect::Incubate {
                player: controller_of(target()),
                count: Amount::ManaValue(target()),
                token: &crate::tokens::INCUBATOR,
            }),
        ]))])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EXCISE: &str = Card::ExciseTheImperfect;
    const BEAR: &str = Prop::GreenCreature;
    const INCUBATOR: &str = "Incubator Token";
    const OTHARRI: &str = Card::OtharriSunsGlory;
    const REBEL: &str = "Rebel Token";
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        // The mana value is read from the permanent as it last was on the battlefield, and its
        // controller, not the caster, gets the Incubator.
        Scenario::new("The exiled permanent's controller incubates its mana value")
            .hand(P0, &[EXCISE])
            .battlefield(P0, &[PLAINS; 3])
            .battlefield(P1, &[BEAR])
            .actions(&[
                ME.casts(EXCISE),
                Resolve,
                THEM.has(Zone::Exile, BEAR, 1),
                THEM.controls(INCUBATOR, 1),
                THEM.counters(INCUBATOR, CounterKind::PlusOne, 2),
                ME.controls(INCUBATOR, 0),
            ]),
        Scenario::new("Excising a token gives its controller an Incubator with no counters")
            .interaction(&[OTHARRI])
            .hand(P0, &[EXCISE])
            .battlefield(P0, &[OTHARRI, PLAINS, PLAINS, PLAINS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(OTHARRI),
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(EXCISE),
                ME.targets(REBEL),
                Resolve,
                ME.controls(REBEL, 0),
                ME.controls(INCUBATOR, 1),
                ME.counters(INCUBATOR, CounterKind::PlusOne, 0),
            ]),
    ];
}
