// Generated from the card store by `just card header`: notes go below the end marker.
//! Kang, Suspicious Captain {3}{R}
//! Legendary Creature — Klingon Warrior Officer, 4/4
//!
//! When Kang enters, choose target creature an opponent controls. Kang and that creature are goaded
//! for as long as you control Kang. (They attack each combat if able and attack a player other than
//! you if able.)
//! Whenever one or more goaded creatures attack, put a +1/+1 counter on target creature you
//! control.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OPPONENTS_CREATURE: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
);

pub static CARD: CardDef = Printed::KangSuspiciousCaptain
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&OPPONENTS_CREATURE)
            .effect(&Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::GoadedMatching(Objects::And(&Objects::This, &target())),
                    when: When::AsUsual,
                },
                duration: Duration::WhileSource(SourceBound::YOU_CONTROL),
            }),
        Ability::triggered(&Trigger::attack_with(
            Players::EachPlayer,
            Filter::All(&[creature(), Filter::Goaded]),
            Declared::at_least(1),
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            creature_you_control(),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Kang and the creature it chose are goaded, and the attack grows a creature of yours",
    )
    .hand(P0, &[Card::KangSuspiciousCaptain])
    .battlefield(P0, &[Card::Mountain; 4])
    .battlefield(P1, &[Prop::Vanilla])
    .library(P0, &[Card::Mountain, Card::Mountain])
    .library(P1, &[Card::Mountain, Card::Mountain])
    .actions(&[
        ME.casts(Card::KangSuspiciousCaptain),
        Resolve,
        Resolve,
        // The goaded creature is declared without asking, because it has to attack.
        advance_to(2, TurnStep::DeclareAttackers),
        THEM.attacking(Prop::Vanilla, 1),
        Resolve,
        ME.counters(Card::KangSuspiciousCaptain, CounterKind::PlusOne, 1),
    ])];
}
