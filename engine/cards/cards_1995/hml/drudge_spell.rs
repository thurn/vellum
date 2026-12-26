// Generated from the card store by `just card header`: notes go below the end marker.
//! Drudge Spell {B}{B}
//! Enchantment
//!
//! {B}, Exile two creature cards from your graveyard: Create a 1/1 black Skeleton creature token.
//! It has "{B}: Regenerate this token."
//! When this enchantment leaves the battlefield, destroy all Skeleton tokens. They can't be
//! regenerated.
// End of the generated card header.
// Provisional (unread fc23ea54ac52, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Drudge Spell
static SKELETON: CardDef = Token::SkeletonToken
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();

pub static CARD: CardDef = Printed::DrudgeSpell
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::exile(
                2,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&create_tokens(you(), &SKELETON, 1)),
        Ability::triggered(&Trigger::LEAVES).effect(&destroy_without_regeneration(permanents(
            Filter::All(&[Filter::Subtype(Subtype::Skeleton), Filter::Token]),
        ))),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card()
    .creating(&[&SKELETON]);
