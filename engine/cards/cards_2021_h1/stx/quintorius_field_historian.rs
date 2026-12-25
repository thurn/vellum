// Generated from the card store by `just card header`: notes go below the end marker.
//! Quintorius, Field Historian {3}{R}{W}
//! Legendary Creature — Elephant Cleric, 2/4
//!
//! Spirits you control get +1/+0.
//! Whenever one or more cards leave your graveyard, create a 3/2 red and white Spirit creature
//! token.
// End of the generated card header.
// Provisional (unread fa1a246eaea1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Quintorius, Field Historian
static SPIRIT: CardDef = Token::SpiritTokenWr.card();

pub static CARD: CardDef = Printed::QuintoriusFieldHistorian
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Spirit),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
