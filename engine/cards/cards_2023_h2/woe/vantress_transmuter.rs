// Generated from the card store by `just card header`: notes go below the end marker.
//! Vantress Transmuter {3}{U}
//! Creature — Human Wizard, 3/4
//!
//! Croaking Curse {1}{U}
//! Sorcery — Adventure
//!
//! Tap target creature. Create a Cursed Role token attached to it. (Enchanted creature is 1/1.)
// End of the generated card header.
// Provisional (unread 12ac39bab131, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CURSED_ROLE, create_role};

pub static CARD: CardDef = card_with_shape(
    Card::VantressTransmuter,
    PrintedShape::VantressTransmuter,
    &[
        Printed::VantressTransmuter,
        Printed::CroakingCurse.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::Keyword(&create_role(&CURSED_ROLE, target())),
            ]))]),
    ],
)
.creating(&[&CURSED_ROLE]);
