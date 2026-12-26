// Generated from the card store by `just card header`: notes go below the end marker.
//! Michiko's Reign of Truth {1}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — Target creature gets +1/+1 until end of turn for each artifact and/or enchantment you
//! control.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Portrait of Michiko
//! Enchantment Creature — Human Noble, 0/0
//!
//! This creature gets +1/+1 for each artifact and/or enchantment you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BONUS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
    yours(),
])));

pub static CARD: CardDef = card_with_shape(
    Card::MichikosReignOfTruth,
    PrintedShape::MichikosReignOfTruth,
    &[
        Printed::MichikosReignOfTruth.abilities(&[
            Ability::chapters::<1, 2>()
                .target(&TargetSpec::creature())
                .effect(&modify(
                    target(),
                    &[Modification::plus_pt_by(&BONUS, &BONUS)],
                    Duration::EndOfTurn,
                )),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::PortraitOfMichiko.abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(&BONUS, &BONUS)],
        })]),
    ],
);
