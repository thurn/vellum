// Generated from the card store by `just card header`: notes go below the end marker.
//! Baru, Wurmspeaker {2}{G}{G}
//! Legendary Creature — Human Druid, 3/3
//!
//! Wurms you control get +2/+2 and have trample.
//! {7}{G}, {T}: Create a 4/4 green Wurm creature token. This ability costs {X} less to activate,
//! where X is the greatest power among Wurms you control.
// End of the generated card header.
// Provisional (unread 27c18fc243db, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Baru, Wurmspeaker
static WURM: CardDef = Token::WurmToken.card();

pub static CARD: CardDef = Printed::BaruWurmspeaker
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Wurm),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::activated(Cost::of(mana("{7}{G}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::Greatest(
                Stat::Power,
                &permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Wurm),
                    Filter::Whose(&Players::You),
                ])),
            ))
            .where_x()
            .effect(&create_tokens(you(), &WURM, 1)),
    ])
    .card()
    .creating(&[&WURM]);
