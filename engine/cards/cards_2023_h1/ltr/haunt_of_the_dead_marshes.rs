// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunt of the Dead Marshes {B}
//! Creature — Nightmare Elf, 1/1
//!
//! When this creature enters, scry 1.
//! {2}{B}: Return this card from your graveyard to the battlefield tapped. Activate only if you
//! control a legendary creature.
// End of the generated card header.
// Provisional (unread f635d0759489, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::HauntOfTheDeadMarshes
    .abilities(&[
        when_enters(&scry(you(), 1)),
        Ability::activated(Cost::mana(mana("{2}{B}")))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .in_graveyard()
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
