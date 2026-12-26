// Generated from the card store by `just card header`: notes go below the end marker.
//! Okiba Reckoner Raid {B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — Each opponent loses 1 life and you gain 1 life.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Nezumi Road Captain
//! Enchantment Creature — Rat Rogue, 2/2
//!
//! Menace
//! Vehicles you control have menace. (They can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::OkibaReckonerRaid,
    PrintedShape::OkibaReckonerRaid,
    &[
        Printed::OkibaReckonerRaid.abilities(&[
            Ability::chapters::<1, 2>().effect(&sequence(&[
                lose_life(each_opponent(), 1),
                gain_life(you(), 1),
            ])),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::NezumiRoadCaptain
            .keywords(Keywords::MENACE)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Vehicle),
                    yours(),
                ])),
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::MENACE)],
            })]),
    ],
);
