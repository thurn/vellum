// Generated from the card store by `just card header`: notes go below the end marker.
//! Incubation Sac {G}
//! Artifact
//!
//! This artifact enters with three oil counters on it.
//! {4}, {T}, Remove an oil counter from this artifact: Create a 3/3 colorless Phyrexian Golem
//! artifact creature token. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 680a2087b14c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Incubation Sac
static PHYREXIAN_GOLEM: CardDef = Token::PhyrexianGolemToken.card();

pub static CARD: CardDef = Printed::IncubationSac
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{4}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Oil)],
        ))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &PHYREXIAN_GOLEM, 1)),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOLEM]);
