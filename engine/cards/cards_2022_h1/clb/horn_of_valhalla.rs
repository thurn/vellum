// Generated from the card store by `just card header`: notes go below the end marker.
//! Horn of Valhalla {1}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each creature you control.
//! Equip {3}
//!
//! Ysgard's Call {X}{W}{W}
//! Sorcery — Adventure
//!
//! Create X 1/1 white Soldier creature tokens. (Then exile this card. You may cast the artifact
//! later from exile.)
// End of the generated card header.
// Provisional (unread e72db3400097, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Horn of Valhalla // Ysgard's Call
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::HornOfValhalla,
    PrintedShape::HornOfValhalla,
    &[
        Printed::HornOfValhalla.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                    PtSigns::Plus,
                )],
            }),
            Ability::equip(mana("{3}")),
        ]),
        Printed::YsgardsCall.abilities(&[Ability::spell().effect(&create_tokens_arriving(
            you(),
            &SOLDIER,
            Amount::X,
            Arrival::NONE,
        ))]),
    ],
)
.creating(&[&SOLDIER]);
