// Generated from the card store by `just card header`: notes go below the end marker.
//! Cultivator Colossus {4}{G}{G}{G}
//! Creature — Plant Beast, */*
//!
//! Trample
//! Cultivator Colossus's power and toughness are each equal to the number of lands you control.
//! When this creature enters, you may put a land card from your hand onto the battlefield tapped.
//! If you do, draw a card and repeat this process.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));

static PUT_A_LAND: Effect = sequence(&[
    may_choose_hidden(
        you(),
        cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    put_onto_battlefield(&PutOnto {
        objects: those(),
        under: None,
        tapped: true,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }),
]);

pub static CARD: CardDef = Printed::CultivatorColossus
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&YOUR_LANDS, &YOUR_LANDS)],
        }),
        when_enters(&repeat_while_then(
            you(),
            &PUT_A_LAND,
            &Condition::Did,
            &draw(you(), 1),
        )),
    ])
    .card();
