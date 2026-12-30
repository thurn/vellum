// Generated from the card store by `just card header`: notes go below the end marker.
//! Glyph of Delusion {U}
//! Instant
//!
//! Put X glyph counters on target creature that target Wall blocked this turn, where X is the power
//! of that blocked creature. The creature gains "This creature doesn't untap during your untap step
//! if it has a glyph counter on it" and "At the beginning of your upkeep, remove a glyph counter
//! from this creature."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlyphOfDelusion
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::Subtype(Subtype::Wall)),
            TargetSpec::creature().blocked_this_turn_by_target(0),
        ])
        .where_x()
        .effect(&sequence(&[
            Effect::AddCounters {
                objects: nth_target(1),
                kind: CounterKind::Glyph,
                count: Amount::Power(nth_target(1)),
            },
            modify(
                nth_target(1),
                &[
                    Modification::Grant(GrantIx::new(0)),
                    Modification::Grant(GrantIx::new(1)),
                ],
                Duration::Indefinite,
            ),
        ]))])
    .grants(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Is(
            Objects::This,
            with_counter(CounterKind::Glyph),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&remove_counters(this(), CounterKind::Glyph, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GLYPH: &str = Card::GlyphOfDelusion;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The creature stays tapped until its glyph counters are gone")
            .interaction(&[Card::WallOfStone])
            .battlefield(P0, &[Prop::GreenCreature])
            .battlefield(P1, &[Card::WallOfStone, Card::Island])
            .hand(P1, &[GLYPH])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Card::WallOfStone),
                THEM.casts(GLYPH),
                ME.counters(Prop::GreenCreature, CounterKind::Glyph, 2),
                advance_to(3, TurnStep::PrecombatMain),
                ME.counters(Prop::GreenCreature, CounterKind::Glyph, 1),
                ME.tapped(Prop::GreenCreature, 1),
                advance_to(5, TurnStep::PrecombatMain),
                ME.counters(Prop::GreenCreature, CounterKind::Glyph, 0),
                ME.tapped(Prop::GreenCreature, 1),
                advance_to(7, TurnStep::PrecombatMain),
                ME.tapped(Prop::GreenCreature, 0),
            ]),
        Scenario::new("Only the creature that the Wall blocked can be chosen after combat")
            .interaction(&[Card::WallOfStone])
            .battlefield(P0, &[Prop::GreenCreature, Prop::Vanilla, Card::Island])
            .battlefield(P1, &[Card::WallOfStone])
            .hand(P0, &[GLYPH])
            .actions(&[
                ME.attacks_with(Prop::GreenCreature),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Card::WallOfStone),
                THEM.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(GLYPH),
                Resolve,
                ME.counters(Prop::GreenCreature, CounterKind::Glyph, 2),
            ]),
    ];
}
