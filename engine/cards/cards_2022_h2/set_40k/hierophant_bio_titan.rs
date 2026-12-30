// Generated from the card store by `just card header`: notes go below the end marker.
//! Hierophant Bio-Titan {10}{G}{G}
//! Creature — Tyranid, 12/12
//!
//! Frenzied Metabolism — As an additional cost to cast this spell, you may remove any number of
//! +1/+1 counters from among creatures you control. This spell costs {2} less to cast for each
//! counter removed this way.
//! Reach, vigilance, ward {2}
//! Titanic — This creature can't be blocked by creatures with power 2 or less.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HierophantBioTitan
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .casting(&[CastingOption::RemoveCountersForReduction {
        counter: &Cost::of_parts(&[CostPart::remove_counter_from(
            CounterKind::PlusOne,
            creature(),
        )]),
        generic: 2,
    }])
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
    ])
    .flavor_words(&[
        FlavorWord::of_cost(0, "Frenzied Metabolism"),
        FlavorWord::new(1, "Titanic"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TITAN: &str = Card::HierophantBioTitan;

    pub const SCENARIOS: &[Scenario] = &[
        // Eight lands leave {4} to take off, so 0 and 1 are not among the numbers offered.
        Scenario::new("Hierophant Bio-Titan offers the numbers of counters that pay for it")
            .permanents(
                P0,
                &[
                    Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 3),
                    Permanent::new(Prop::Flier).counters(CounterKind::PlusOne, 1),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                    Permanent::new(Card::Forest),
                ],
            )
            .hand(P0, &[TITAN])
            .actions(&[
                ME.casts(TITAN),
                ME.deciding(DecisionKind::Mode, 3),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.picks(Prop::Vanilla),
                ME.picks(Prop::Flier),
                ME.tapped(Card::Forest, 8),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 2),
                Resolve,
                ME.pt(TITAN, 12, 12),
            ]),
    ];
}
