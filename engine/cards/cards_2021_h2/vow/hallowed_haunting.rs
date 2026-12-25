// Generated from the card store by `just card header`: notes go below the end marker.
//! Hallowed Haunting {2}{W}{W}
//! Enchantment
//!
//! As long as you control seven or more enchantments, creatures you control have flying and
//! vigilance.
//! Whenever you cast an enchantment spell, create a white Spirit Cleric creature token with "This
//! token's power and toughness are each equal to the number of Spirits you control."
// End of the generated card header.
// Provisional (unread 7e453f59032a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hallowed Haunting
static SPIRIT_CLERIC: CardDef = Token::SpiritClericToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();

pub static CARD: CardDef = Printed::HallowedHaunting
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::VIGILANCE),
            )],
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&create_tokens(you(), &SPIRIT_CLERIC, 1)),
    ])
    .card()
    .creating(&[&SPIRIT_CLERIC]);
