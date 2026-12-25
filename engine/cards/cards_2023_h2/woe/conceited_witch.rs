// Generated from the card store by `just card header`: notes go below the end marker.
//! Conceited Witch {2}{B}
//! Creature — Human Warlock, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//!
//! Price of Beauty {B}
//! Sorcery — Adventure
//!
//! Create a Wicked Role token attached to target creature you control. (Then exile this card. You
//! may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread 8e7aeb26b5d3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{WICKED_ROLE, create_role};

pub static CARD: CardDef = card_with_shape(
    Card::ConceitedWitch,
    PrintedShape::ConceitedWitch,
    &[
        Printed::ConceitedWitch.keywords(Keywords::MENACE),
        Printed::PriceOfBeauty.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::Keyword(&create_role(&WICKED_ROLE, target())))]),
    ],
)
.creating(&[&WICKED_ROLE]);
