// Generated from the card store by `just card header`: notes go below the end marker.
//! Mabel, Heir to Cragflame {1}{R}{W}
//! Legendary Creature — Mouse Soldier, 3/3
//!
//! Other Mice you control get +1/+1.
//! When Mabel enters, create Cragflame, a legendary colorless Equipment artifact token with
//! "Equipped creature gets +1/+1 and has vigilance, trample, and haste" and equip {2}.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CRAGFLAME: CardDef = Token::Cragflame
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(
                    Keywords::VIGILANCE
                        .union(Keywords::TRAMPLE)
                        .union(Keywords::HASTE),
                ),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();

pub static CARD: CardDef = Printed::MabelHeirToCragflame
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Mouse),
                yours(),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        when_enters(&create_tokens(you(), &CRAGFLAME, 1)),
    ])
    .card()
    .creating(&[&CRAGFLAME]);
