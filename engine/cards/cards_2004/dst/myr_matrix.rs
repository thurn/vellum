// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Matrix {5}
//! Artifact
//!
//! Indestructible (Effects that say "destroy" don't destroy this artifact.)
//! Myr creatures get +1/+1.
//! {5}: Create a 1/1 colorless Myr artifact creature token.
// End of the generated card header.
// Provisional (unread 010ba4318694, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Myr Matrix
static MYR: CardDef = Token::MyrToken.card();

pub static CARD: CardDef = Printed::MyrMatrix
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Myr),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{5}"))).effect(&create_tokens(you(), &MYR, 1)),
    ])
    .card()
    .creating(&[&MYR]);
