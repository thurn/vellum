// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumra, Bellow of the Woods {4}{G}{G}
//! Legendary Creature — Elemental Bear, */*
//!
//! Reach, vigilance
//! Lumra's power and toughness are each equal to the number of lands you control.
//! When Lumra enters, mill four cards. Then return all land cards from your graveyard to the
//! battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The number of lands you control.
static LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::LumraBellowOfTheWoods
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&LANDS, &LANDS)],
        }),
        when_enters(&sequence(&[
            mill(you(), 4),
            put_onto_battlefield(&PutOnto {
                objects: cards_in(Zone::Graveyard, &Players::You, land()),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ])),
    ])
    .card();
