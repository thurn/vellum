// Generated from the card store by `just card header`: notes go below the end marker.
//! Allied Teamwork {2}{W}
//! Enchantment
//!
//! When this enchantment enters, create a 1/1 white Ally creature token.
//! Allies you control get +1/+1.
// End of the generated card header.
// Provisional (unread 9bf9ce8a18b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Allied Teamwork
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::AlliedTeamwork
    .abilities(&[
        when_enters(&create_tokens(you(), &ALLY, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Ally),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card()
    .creating(&[&ALLY]);
