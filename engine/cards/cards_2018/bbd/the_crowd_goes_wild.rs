// Generated from the card store by `just card header`: notes go below the end marker.
//! The Crowd Goes Wild {X}{G}
//! Sorcery
//!
//! Assist (Another player can pay up to {X} of this spell's cost. You choose the value of X.)
//! Support X. (Put a +1/+1 counter on each of up to X target creatures.)
//! Each creature with a +1/+1 counter on it gains trample until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheCrowdGoesWild
    .casting(&[CastingOption::Assist])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::PlusOne),
                ])),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).says_each()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CROWD: &str = Card::TheCrowdGoesWild;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An opponent pays for X of The Crowd Goes Wild, which puts two counters")
            .hand(P0, &[CROWD])
            .battlefield(P0, &[Card::Forest, Card::Forest, Prop::Vanilla])
            .battlefield(P1, &[Card::Forest, Prop::Flier])
            .actions(&[
                ME.casts(CROWD),
                ME.x(2),
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                THEM.chooses_number(1),
                ME.tapped(Card::Forest, 2),
                THEM.tapped(Card::Forest, 1),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 2),
                THEM.pt(Prop::Flier, 4, 2),
            ]),
        Scenario::new("With X 0 nobody is asked, and a creature with a counter gains trample")
            .hand(P0, &[CROWD])
            .battlefield(P0, &[Card::Forest])
            .permanents(
                P0,
                &[Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P1, &[Card::Forest, Prop::Vanilla])
            .actions(&[
                ME.casts(CROWD),
                ME.x(0),
                THEM.tapped(Card::Forest, 0),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
