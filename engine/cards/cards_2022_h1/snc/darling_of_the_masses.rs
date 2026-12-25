// Generated from the card store by `just card header`: notes go below the end marker.
//! Darling of the Masses {2}{G}{W}
//! Creature — Elf Citizen, 2/4
//!
//! Other Citizens you control get +1/+0.
//! Whenever this creature attacks, create a 1/1 green and white Citizen creature token.
// End of the generated card header.
// Provisional (unread d96bac479582, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Darling of the Masses
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::DarlingOfTheMasses
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Citizen),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        whenever_attacks(&create_tokens(you(), &CITIZEN, 1)),
    ])
    .card()
    .creating(&[&CITIZEN]);
