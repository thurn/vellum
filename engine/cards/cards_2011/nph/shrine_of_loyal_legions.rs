// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrine of Loyal Legions {2}
//! Artifact
//!
//! At the beginning of your upkeep and whenever you cast a white spell, put a charge counter on
//! this artifact.
//! {3}, {T}, Sacrifice this artifact: Create a 1/1 colorless Phyrexian Myr artifact creature token
//! for each charge counter on this artifact.
// End of the generated card header.
// Provisional (unread e588f5a3bbb8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Shrine of Loyal Legions
const EVENT_TRIGGER_0: Trigger = Trigger::casts(Players::You, Filter::Colors(Colors::WHITE));
const EVENT_TRIGGER_1: Trigger =
    Trigger::step(TurnStep::Upkeep, Players::You).also(&EVENT_TRIGGER_0);
static PHYREXIAN_MYR: CardDef = Token::PhyrexianMyrToken.card();

pub static CARD: CardDef = Printed::ShrineOfLoyalLegions
    .abilities(&[
        Ability::triggered(&EVENT_TRIGGER_1).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &create_tokens_arriving(
                you(),
                &PHYREXIAN_MYR,
                Amount::Counters(Objects::This, CounterKind::Charge),
                Arrival::NONE,
            ),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&PHYREXIAN_MYR]);
