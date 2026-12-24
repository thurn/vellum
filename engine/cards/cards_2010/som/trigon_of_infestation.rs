// Generated from the card store by `just card header`: notes go below the end marker.
//! Trigon of Infestation {4}
//! Artifact
//!
//! This artifact enters with three charge counters on it.
//! {G}{G}, {T}: Put a charge counter on this artifact.
//! {2}, {T}, Remove a charge counter from this artifact: Create a 1/1 green Phyrexian Insect
//! creature token with infect.
// End of the generated card header.
// Provisional (unread 2cf6b06a1373, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Trigon of Infestation
static PHYREXIAN_INSECT: CardDef = Token::PhyrexianInsectToken
    .keywords(Keywords::INFECT)
    .card();

pub static CARD: CardDef = Printed::TrigonOfInfestation
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(mana("{G}{G}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Charge)],
        ))
        .effect(&create_tokens(you(), &PHYREXIAN_INSECT, 1)),
    ])
    .card()
    .creating(&[&PHYREXIAN_INSECT]);
