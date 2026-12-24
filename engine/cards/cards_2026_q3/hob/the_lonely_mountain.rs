// Generated from the card store by `just card header`: notes go below the end marker.
//! The Lonely Mountain
//! Land — Mountain
//!
//! ({T}: Add {R}.)
//! This land enters tapped unless you control an Equipment.
//! {4}{R}, {T}: Create a 2/2 red Dwarf creature token. This ability costs {1} less to activate for
//! each Equipment you control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 4173a9e0392d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Lonely Mountain
static DWARF: CardDef = Token::DwarfToken.card();

pub static CARD: CardDef = Printed::TheLonelyMountain
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Subtype(Subtype::Equipment),
        )),
        Ability::activated(Cost::of(mana("{4}{R}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Whose(&Players::You),
            ]))))
            .as_a_sorcery()
            .effect(&create_tokens(you(), &DWARF, 1)),
    ])
    .card()
    .creating(&[&DWARF]);
