// Generated from the card store by `just card header`: notes go below the end marker.
//! Charisma Bobblehead {3}
//! Artifact — Bobblehead
//!
//! {T}: Add one mana of any color.
//! {4}, {T}: Create X 1/1 white Soldier creature tokens, where X is the number of Bobbleheads you
//! control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread e82fd2ebee44, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Charisma Bobblehead
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::CharismaBobblehead
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &SOLDIER,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Bobblehead),
                    Filter::Whose(&Players::You),
                ]))),
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&SOLDIER]);
