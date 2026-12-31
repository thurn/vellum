// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Pair {4}{G}{G}
//! Enchantment
//!
//! Whenever a creature enters, if you cast it from your hand, you may search your library for a
//! creature card with the same total power and toughness, put it onto the battlefield, then
//! shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SAME_TOTAL: Filter = Filter::All(&[
    creature(),
    Filter::stat(
        Stat::PowerPlusToughness,
        Comparison::Equal,
        StatValue::Amount(&Amount::Sum(
            &Amount::Power(Objects::TriggeredOn),
            &Amount::Toughness(Objects::TriggeredOn),
        )),
    ),
]);

pub static CARD: CardDef = Printed::WildPair
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Enters,
        vellum_card::Subject::A(creature()),
    ))
    .only_if(&Condition::All(&[
        Condition::CastFrom(Objects::TriggeredOn, Zone::Hand),
        Condition::Is(Objects::TriggeredOn, Filter::Owned(&Players::You)),
    ]))
    .effect(&may(
        you(),
        &search(you(), SAME_TOTAL, Found::OntoBattlefield),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // "If you cast it from your hand": another player's creature is not one you cast.
        Scenario::new("Wild Pair ignores a creature an opponent casts")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::WildPair])
            .library(P0, &[Card::GrizzlyBears, Card::Plains])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .hand(P1, &[Card::GrizzlyBears])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                THEM.casts(Card::GrizzlyBears),
                Resolve,
                advance_to(2, TurnStep::End),
                ME.has(Zone::Battlefield, "Grizzly Bears", 0),
            ]),
        // The Serpent is cast with X as 0 and dies before the ability resolves. It is still a
        // creature its controller cast from their hand, with total power and toughness 0.
        Scenario::new("Wild Pair searches for a creature that has already died")
            .interaction(&[Card::StonecoilSerpent, Card::AdaptiveShimmerer])
            .battlefield(P0, &[Card::WildPair])
            .hand(P0, &[Card::StonecoilSerpent])
            .library(P0, &[Card::AdaptiveShimmerer, Card::Island])
            .actions(&[
                ME.casts(Card::StonecoilSerpent),
                Resolve,
                ME.has(Zone::Graveyard, Card::StonecoilSerpent, 1),
                Resolve,
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::AdaptiveShimmerer),
                ME.controls(Card::AdaptiveShimmerer, 1),
            ]),
    ];
}
