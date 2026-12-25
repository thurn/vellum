// Generated from the card store by `just card header`: notes go below the end marker.
//! Besotted Knight {3}{W}
//! Creature — Human Knight, 3/3
//!
//! Betroth the Beast {W}
//! Sorcery — Adventure
//!
//! Create a Royal Role token attached to target creature you control. (Enchanted creature gets
//! +1/+1 and has ward {1}.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ROYAL_ROLE, create_role};

pub static CARD: CardDef = card_with_shape(
    Card::BesottedKnight,
    PrintedShape::BesottedKnight,
    &[
        Printed::BesottedKnight.abilities(&[]),
        Printed::BetrothTheBeast.abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&Effect::Keyword(&create_role(&ROYAL_ROLE, target())))]),
    ],
)
.creating(&[&ROYAL_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
