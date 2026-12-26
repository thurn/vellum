// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone-Giant of High Pass {5}{R}{R}
//! Creature — Giant, 7/7
//!
//! Whenever this creature enters or attacks, create a 3/1 colorless Wall artifact creature token
//! with defender named Stone Boulder.
//! {2}{R}, Sacrifice an artifact: This creature deals 4 damage to any target.
// End of the generated card header.
// Provisional (unread 45582b579c37, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stone-Giant of High Pass
static STONE_BOULDER: CardDef = Token::StoneBoulder.keywords(Keywords::DEFENDER).card();
static PAIRED_EFFECT_1: Effect = create_tokens(you(), &STONE_BOULDER, 1);

pub static CARD: CardDef = Printed::StoneGiantOfHighPass
    .abilities(&[
        when_enters(&PAIRED_EFFECT_1),
        whenever_attacks(&PAIRED_EFFECT_1).in_paragraph_before(),
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4)),
    ])
    .card()
    .creating(&[&STONE_BOULDER]);
