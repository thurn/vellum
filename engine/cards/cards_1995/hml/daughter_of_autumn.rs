// Generated from the card store by `just card header`: notes go below the end marker.
//! Daughter of Autumn {2}{G}{G}
//! Legendary Creature — Avatar, 2/4
//!
//! {W}: The next 1 damage that would be dealt to target white creature this turn is dealt to
//! Daughter of Autumn instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaughterOfAutumn
    .abilities(&[Ability::activated(Cost::mana(mana("{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
            ]),
        ))
        .effect(&redirect_next_from_target_to_this(RedirectedAmount::Fixed(
            1,
        )))])
    .card();
