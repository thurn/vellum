// Generated from the card store by `just card header`: notes go below the end marker.
//! Promise of Loyalty {4}{W}
//! Sorcery
//!
//! Each player puts a vow counter on a creature they control and sacrifices the rest. Each of those
//! creatures can't attack you or planeswalkers you control for as long as it has a vow counter on
//! it.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PromiseOfLoyalty
    .abilities(&[Ability::spell().effect(&sequence(&[
        put_counter_and_sacrifice_rest(each_player(), creature(), CounterKind::Vow),
        change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::AttackYouOrYourPlaneswalkers(Objects::Those),
                when: When::Never,
            },
            Duration::WhileAffectedHas(CounterKind::Vow),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PROMISE: &str = Card::PromiseOfLoyalty;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Promise of Loyalty leaves each player one creature with a vow counter")
            .battlefield(P0, &[Card::Plains; 5])
            .permanents(
                P0,
                &[Permanent::new(Prop::Vanilla), Permanent::new(Prop::Flier)],
            )
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[PROMISE])
            .actions(&[
                ME.casts(PROMISE),
                Resolve,
                ME.picks(Prop::Flier),
                THEM.picks(Prop::Vanilla),
                ME.counters(Prop::Flier, CounterKind::Vow, 1),
                ME.controls(Prop::Vanilla, 0),
                THEM.counters(Prop::Vanilla, CounterKind::Vow, 1),
                THEM.controls(Prop::Flier, 0),
            ]),
        // P1's creature has only P2 left to attack, so nothing asks whom it attacks.
        Scenario::new("a creature that made a promise attacks another player instead")
            .seats(3)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Plains; 5])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[PROMISE])
            .actions(&[
                ME.casts(PROMISE),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                Player(P2).life(18),
            ]),
    ];
}
