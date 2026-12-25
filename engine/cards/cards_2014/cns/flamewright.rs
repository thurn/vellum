// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamewright {R}{W}
//! Creature — Human Artificer, 1/1
//!
//! {1}, {T}: Create a 1/1 colorless Construct artifact creature token with defender.
//! {T}, Sacrifice a creature with defender: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 9d6634ea0c6a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Flamewright
static CONSTRUCT: CardDef = Token::ConstructToken.keywords(Keywords::DEFENDER).card();

pub static CARD: CardDef = Printed::Flamewright
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &CONSTRUCT,
            1,
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::DEFENDER),
            ])),
        ]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .card()
    .creating(&[&CONSTRUCT]);
