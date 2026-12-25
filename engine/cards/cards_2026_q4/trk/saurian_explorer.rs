// Generated from the card store by `just card header`: notes go below the end marker.
//! Saurian Explorer {3}{G}
//! Creature — Dinosaur Scout, 4/3
//!
//! Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
//! {6}: Create a tapped Planet land token named New Planet with "{T}: Add one mana of any color."
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 14c8c80ae804, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Saurian Explorer
static NEW_PLANET: CardDef = Token::NewPlanet
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SaurianExplorer
    .abilities(&[
        Ability::triggered(&TRIGGER_1).landfall().effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{6}")))
            .as_a_sorcery()
            .effect(&create_tapped_tokens(you(), &NEW_PLANET, 1)),
    ])
    .card()
    .creating(&[&NEW_PLANET]);
