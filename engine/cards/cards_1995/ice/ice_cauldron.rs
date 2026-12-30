// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice Cauldron {4}
//! Artifact
//!
//! {X}, {T}: You may exile a nonland card from your hand. You may cast that card for as long as it
//! remains exiled. Put a charge counter on this artifact and note the type and amount of mana spent
//! to pay this activation cost. Activate only if there are no charge counters on this artifact.
//! {T}, Remove a charge counter from this artifact: Add this artifact's last noted type and amount
//! of mana. Spend this mana only to cast the last card exiled with this artifact.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceCauldron
    .abilities(&[
        Ability::activated(Cost::of(ManaCost::X, &[CostPart::TAP]))
            .effect(&sequence(&[
                may_choose(
                    you(),
                    cards_in(Zone::Hand, &you(), nonland()),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile_linked(those()),
                permit_cast(you(), those(), Duration::Indefinite, CastTerms::PLAIN),
                add_counters(this(), CounterKind::Charge, 1),
                note_mana_amount_spent(),
            ]))
            .only_if(&Condition::Compare(
                Amount::Counters(this(), CounterKind::Charge),
                Comparison::Equal,
                Amount::Fixed(0),
            )),
        Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove(CounterKind::Charge)]),
            &Term::LAST_NOTED_AMOUNTS,
        )
        .spent_only(&ManaRestriction::LAST_EXILED),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAULDRON: &str = Card::IceCauldron;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The mana put in the Cauldron pays part of the exiled card's cost later")
            .interaction(&[Card::AirElemental])
            .battlefield(P0, &[CAULDRON, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Card::AirElemental])
            .library(P0, &[Card::Swamp; 8])
            .library(P1, &[Card::Swamp; 8])
            .actions(&[
                ME.activates(CAULDRON, 0),
                ME.x(2),
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, Card::AirElemental, 1),
                ME.counters(CAULDRON, CounterKind::Charge, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Card::AirElemental),
                Resolve,
                ME.controls(Card::AirElemental, 1),
                ME.counters(CAULDRON, CounterKind::Charge, 0),
            ]),
        // With no card exiled the counter is made, and the mana can't be spent: the three lands pay
        // for no five-mana spell, so the Swamp they drew is all they can play.
        Scenario::new("The Cauldron's mana casts no card from the hand")
            .interaction(&[Card::AirElemental])
            .battlefield(P0, &[CAULDRON, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Card::AirElemental])
            .library(P0, &[Card::Swamp; 8])
            .library(P1, &[Card::Swamp; 8])
            .actions(&[
                ME.activates(CAULDRON, 0),
                ME.x(2),
                Resolve,
                ME.no(),
                ME.counters(CAULDRON, CounterKind::Charge, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];
}
