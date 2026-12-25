// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Throne of Tarkir {4}
//! Legendary Artifact — Equipment
//!
//! Equipped creature has defender and "{2}, {T}: Other creatures you control gain trample and get
//! +X/+X until end of turn, where X is this creature's power."
//! Equip {3}
// End of the generated card header.
// Provisional (unread 20fc6aa26951, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonThroneOfTarkir
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::DEFENDER),
                Modification::grant(0),
            ],
        })
        .where_x(),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::pt_by(
                    &Amount::Power(Objects::This),
                    &Amount::Power(Objects::This),
                    PtSigns::Plus,
                ),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
