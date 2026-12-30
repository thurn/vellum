// Generated from the card store by `just card header`: notes go below the end marker.
//! Banquet Guests {X}{G}{W}
//! Creature — Halfling Citizen, 0/0
//!
//! Affinity for Foods (This spell costs {1} less to cast for each Food you control.)
//! Trample
//! This creature enters with twice X +1/+1 counters on it.
//! {2}, Sacrifice a Food: This creature gains indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AFFINITY: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Food),
        Filter::Whose(&Players::You),
    ]))));

pub static CARD: CardDef = Printed::BanquetGuests
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::affinity(&AFFINITY),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Times(2, &Amount::X),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Food))],
        ))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GUESTS: &str = Card::BanquetGuests;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Banquet Guests with X of zero dies")
        .hand(P0, &[GUESTS])
        .battlefield(P0, &[Card::Forest, Card::Plains])
        .actions(&[
            ME.casts(GUESTS),
            Resolve,
            ME.controls(GUESTS, 0),
            ME.has(Zone::Graveyard, GUESTS, 1),
        ])];
}
