// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonewright {R}
//! Creature — Human Shaman, 1/1
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as Stonewright is paired with another creature, each of those creatures has "{R}: This
//! creature gets +1/+0 until end of turn."
// End of the generated card header.
// Provisional (unread ba32205cef33, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stonewright
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
