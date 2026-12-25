// Generated from the card store by `just card header`: notes go below the end marker.
//! Scuttletide {1}{U}
//! Enchantment
//!
//! {1}, Discard a card: Create a 0/3 blue Crab creature token.
//! Delirium — Crabs you control get +1/+1 as long as there are four or more card types among cards
//! in your graveyard.
// End of the generated card header.
// Provisional (unread e3da0f6c9905, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Scuttletide
static CRAB: CardDef = Token::CrabToken.card();

pub static CARD: CardDef = Printed::Scuttletide
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)]))
            .effect(&create_tokens(you(), &CRAB, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Crab),
            ])),
            condition: Some(Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card()
    .creating(&[&CRAB]);
