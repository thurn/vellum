// Generated from the card store by `just card header`: notes go below the end marker.
//! Tendershoot Dryad {4}{G}
//! Creature — Dryad, 2/2
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! At the beginning of each upkeep, create a 1/1 green Saproling creature token.
//! Saprolings you control get +2/+2 as long as you have the city's blessing.
// End of the generated card header.
// Provisional (unread 695ef12596f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tendershoot Dryad
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::TendershootDryad
    .keywords(Keywords::ASCEND)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&create_tokens(you(), &SAPROLING, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Saproling),
            ])),
            condition: Some(Condition::Holds(
                Players::You,
                PlayerDesignation::CitysBlessing,
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card()
    .creating(&[&SAPROLING]);
