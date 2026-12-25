// Generated from the card store by `just card header`: notes go below the end marker.
//! Trostani, Selesnya's Voice {G}{G}{W}{W}
//! Legendary Creature — Dryad, 2/5
//!
//! Whenever another creature you control enters, you gain life equal to that creature's toughness.
//! {1}{G}{W}, {T}: Populate. (Create a token that's a copy of a creature token you control.)
// End of the generated card header.
// Provisional (unread 6d360aca3ec5, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TrostaniSelesnyasVoice
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(Objects::TriggeredOn),
        }),
        Ability::activated(Cost::of(mana("{1}{G}{W}"), &[CostPart::TAP])).effect(&populate()),
    ])
    .card();
