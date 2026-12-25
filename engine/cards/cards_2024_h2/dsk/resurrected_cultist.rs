// Generated from the card store by `just card header`: notes go below the end marker.
//! Resurrected Cultist {2}{B}
//! Creature — Human Cleric, 4/1
//!
//! Delirium — {2}{B}{B}: Return this card from your graveyard to the battlefield with a finality
//! counter on it. Activate only if there are four or more card types among cards in your graveyard
//! and only as a sorcery. (If a creature with a finality counter on it would die, exile it
//! instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::ResurrectedCultist
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}{B}")))
        .as_a_sorcery()
        .only_if(&DELIRIUM)
        .in_graveyard()
        .effect(&put_onto_battlefield(&PutOnto {
            objects: this(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[(CounterKind::Finality, Amount::Fixed(1))],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
