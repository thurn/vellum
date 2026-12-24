// Generated from the card store by `just card header`: notes go below the end marker.
//! Stern Mentor {3}{U}
//! Creature — Human Wizard, 2/2
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as this creature is paired with another creature, each of those creatures has "{T}:
//! Target player mills two cards."
// End of the generated card header.
// Provisional (unread 6f0d4aa55625, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SternMentor
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 2))])
    .card();
