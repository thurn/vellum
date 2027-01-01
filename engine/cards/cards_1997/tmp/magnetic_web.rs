// Generated from the card store by `just card header`: notes go below the end marker.
//! Magnetic Web {2}
//! Artifact
//!
//! If a creature with a magnet counter on it attacks, all creatures with magnet counters on them
//! attack if able.
//! Whenever a creature with a magnet counter on it attacks, all creatures with magnet counters on
//! them block that creature this turn if able.
//! {1}, {T}: Put a magnet counter on target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MAGNETIC: Filter = Filter::WithCounter(Some(CounterKind::Magnet));

const MAGNETIC_CREATURE_ATTACKS: Trigger = Trigger::of(
    TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[creature(), MAGNETIC])),
);

pub static CARD: CardDef = Printed::MagneticWeb
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: each_player(),
            what: Governed::AllAttackIfAnyMatchingDoes(MAGNETIC),
            when: When::AsUsual,
        }),
        Ability::triggered(&MAGNETIC_CREATURE_ATTACKS).effect(&change_rule(
            &RuleChange {
                players: you(),
                what: Governed::MustBlockBy {
                    attackers: that_card(),
                    blockers: &MAGNETIC,
                },
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::Magnet, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // With one attacker declared, the next is listed by counting requirements on a copy of
        // the board without it, where Orcish Oriflamme's bonus has to be worked out again.
        Scenario::new("a magnet creature beside an attacking-creature bonus brings the other")
            .interaction(&[Card::OrcishOriflamme])
            .battlefield(P0, &[Card::MagneticWeb])
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::Vanilla).counters(CounterKind::Magnet, 1),
                    Permanent::new(Prop::Flier).counters(CounterKind::Magnet, 1),
                    Permanent::new(Card::OrcishOriflamme),
                ],
            )
            .at(2, P1, TurnStep::BeginningOfCombat)
            .library(P1, &[Card::Island; 3])
            .actions(&[
                THEM.attacks_with(Prop::Flier),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.tapped(Prop::Flier, 1),
                THEM.tapped(Prop::Vanilla, 1),
            ]),
    ];
}
