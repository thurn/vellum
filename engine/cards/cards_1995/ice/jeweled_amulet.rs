// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeweled Amulet {0}
//! Artifact
//!
//! {1}, {T}: Put a charge counter on this artifact. Note the type of mana spent to pay this
//! activation cost. Activate only if there are no charge counters on this artifact.
//! {T}, Remove a charge counter from this artifact: Add one mana of this artifact's last noted
//! type.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeweledAmulet
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::Charge, 1),
                note_mana_spent(),
            ]))
            .only_if(&Condition::Compare(
                Amount::Counters(this(), CounterKind::Charge),
                Comparison::Equal,
                Amount::Fixed(0),
            )),
        Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove(CounterKind::Charge)]),
            &[Term::last_noted()],
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AMULET: &str = Card::JeweledAmulet;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Amulet notes white, and makes the second white mana of a cost")
            .battlefield(P0, &[AMULET, Card::Plains])
            .hand(P0, &[Card::Island, Prop::Flier])
            .library(P0, &[Card::Swamp, Card::Swamp])
            .library(P1, &[Card::Swamp, Card::Swamp])
            .actions(&[
                ME.activates(AMULET, 0),
                Resolve,
                ME.counters(AMULET, CounterKind::Charge, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.plays(Card::Island),
                ME.casts(Prop::Flier),
                ME.counters(AMULET, CounterKind::Charge, 0),
                Resolve,
                ME.controls(Prop::Flier, 1),
            ]),
        Scenario::new("The Amulet notes colorless mana, which is a type")
            .battlefield(P0, &[AMULET, Card::Wastes])
            .hand(P0, &[Card::Swamp, Prop::FlashCreature])
            .library(P0, &[Card::Swamp, Card::Swamp])
            .library(P1, &[Card::Swamp, Card::Swamp])
            .actions(&[
                ME.activates(AMULET, 0),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.plays(Card::Swamp),
                ME.casts(Prop::FlashCreature),
                Resolve,
                ME.counters(AMULET, CounterKind::Charge, 0),
                ME.controls(Prop::FlashCreature, 1),
            ]),
        // The only plays are the land and a pass: two lands can't pay for the creature.
        Scenario::new("With no type noted, a counter from elsewhere makes no mana")
            .permanents(
                P0,
                &[
                    Permanent::new(AMULET).counters(CounterKind::Charge, 1),
                    Permanent::new(Card::Wastes),
                    Permanent::new(Card::Swamp),
                ],
            )
            .hand(P0, &[Prop::FlashCreature, Card::Forest])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    ];
}
