// Generated from the card store by `just card header`: notes go below the end marker.
//! PuPu UFO {2}
//! Artifact Creature — Construct Alien, 0/4
//!
//! Flying
//! {T}: You may put a land card from your hand onto the battlefield.
//! {3}: Until end of turn, this creature's base power becomes equal to the number of Towns you
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of Towns you control."
static TOWNS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Town),
    yours(),
])));

pub static CARD: CardDef = Printed::PupuUfo
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), land()),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ])),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[Modification::SetBasePower(&TOWNS)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
