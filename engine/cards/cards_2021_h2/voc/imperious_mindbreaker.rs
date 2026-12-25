// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperious Mindbreaker {1}{U}{U}
//! Creature — Human Wizard, 1/4
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as Imperious Mindbreaker is paired with another creature, each of those creatures has
//! "Whenever this creature attacks, each opponent mills cards equal to its toughness."
// End of the generated card header.
// Provisional (unread 3570680cd3d5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImperiousMindbreaker
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (3, Reference::It),
    ])])
    .grants(&[whenever_attacks(&Effect::Mill {
        player: each_opponent(),
        count: Amount::Toughness(Objects::This),
    })])
    .card();
