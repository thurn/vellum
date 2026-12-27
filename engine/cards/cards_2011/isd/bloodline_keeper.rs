// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodline Keeper {2}{B}{B}
//! Creature — Vampire, 3/3
//!
//! Flying
//! {T}: Create a 2/2 black Vampire creature token with flying.
//! {B}: Transform this creature. Activate only if you control five or more Vampires.
//!
//! Lord of Lineage
//! Creature — Vampire, 5/5
//!
//! Flying
//! Other Vampire creatures you control get +2/+2.
//! {T}: Create a 2/2 black Vampire creature token with flying.
// End of the generated card header.
// Provisional (unread 6261dc8c196c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Bloodline Keeper // Lord of Lineage
static VAMPIRE: CardDef = Token::VampireToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = card_with_shape(
    Card::BloodlineKeeper,
    PrintedShape::BloodlineKeeper,
    &[
        Printed::BloodlineKeeper
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::activated(Cost::TAP).effect(&create_tokens(you(), &VAMPIRE, 1)),
                Ability::activated(Cost::mana(mana("{B}")))
                    .only_if(&Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Vampire),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(5),
                    ))
                    .effect(&transform(this())),
            ]),
        Printed::LordOfLineage
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::Other(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Subtype(Subtype::Vampire),
                    ]))),
                    condition: None,
                    modifications: &[Modification::ModifyPt(2, 2)],
                }),
                Ability::activated(Cost::TAP).effect(&create_tokens(you(), &VAMPIRE, 1)),
            ]),
    ],
)
.creating(&[&VAMPIRE]);
