// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyoshi Battle Fan {2}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 1/1 white Ally creature token, then attach this Equipment
//! to it.
//! Equipped creature gets +1/+0.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kyoshi Battle Fan
static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::KyoshiBattleFan
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &ALLY, 1),
            Effect::Attach {
                objects: this(),
                to: Objects::Those,
            },
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&ALLY]);
