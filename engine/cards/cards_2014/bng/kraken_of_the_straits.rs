// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraken of the Straits {5}{U}{U}
//! Creature — Kraken, 6/6
//!
//! Creatures with power less than the number of Islands you control can't block this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrakenOfTheStraits
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::stat(
            Stat::Power,
            Comparison::LessThan,
            StatValue::Amount(&Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                Filter::Whose(&Players::You),
            ])))),
        )),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KRAKEN: &str = Card::KrakenOfTheStraits;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A creature with power less than your Islands can't block the Kraken")
            .battlefield(P0, &[KRAKEN, Card::Island, Card::Island, Card::Island])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KRAKEN),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(14),
                THEM.has(Zone::Battlefield, Prop::Vanilla, 1),
            ]),
        Scenario::new("A creature with power equal to your Islands can block the Kraken")
            .battlefield(P0, &[KRAKEN, Card::Island, Card::Island])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(KRAKEN),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
    ];
}
