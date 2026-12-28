// Generated from the card store by `just card header`: notes go below the end marker.
//! Silvan Reveler {2}{G}{U}
//! Creature — Elf Citizen, 3/2
//!
//! When this creature enters, draw a card, then discard a card. If you discard a land card this
//! way, put it from your graveyard onto the battlefield tapped.
//! Landfall — Whenever a land you control enters, you may pay {1}{G}{U}. If you do, return this
//! card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDFALL: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static DISCARDED_LAND_RETURNS: PutOnto = PutOnto {
    objects: matching(
        &Objects::Those,
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::InZone(Zone::Graveyard),
        ]),
    ),
    under: None,
    tapped: true,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::SilvanReveler
    .abilities(&[
        when_enters(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            put_onto_battlefield(&DISCARDED_LAND_RETURNS),
        ])),
        Ability::triggered(&LANDFALL)
            .in_graveyard()
            .landfall()
            .effect(&sequence(&[
                may_pay(you(), mana("{1}{G}{U}")),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .card();
