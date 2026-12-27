// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammer of Purphoros {1}{R}{R}
//! Legendary Enchantment Artifact
//!
//! Creatures you control have haste.
//! {2}{R}, {T}, Sacrifice a land: Create a 3/3 colorless Golem enchantment artifact creature token.
// End of the generated card header.
// Provisional (unread aa78325546e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hammer of Purphoros
static GOLEM: CardDef = Token::GolemToken.card();

pub static CARD: CardDef = Printed::HammerOfPurphoros
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::LAND)),
            ],
        ))
        .effect(&create_tokens(you(), &GOLEM, 1)),
    ])
    .card()
    .creating(&[&GOLEM]);
