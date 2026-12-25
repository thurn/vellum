// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferocious Werefox {3}{G}
//! Creature — Elf Fox Warrior, 4/3
//!
//! Trample
//!
//! Guard Change {1}{G}
//! Instant — Adventure
//!
//! Create a Monster Role token attached to target creature you control. (Enchanted creature gets
//! +1/+1 and has trample.)
// End of the generated card header.
// Provisional (unread 41c2e3362a20, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{MONSTER_ROLE, create_role};

pub static CARD: CardDef = card_with_shape(
    Card::FerociousWerefox,
    PrintedShape::FerociousWerefox,
    &[
        Printed::FerociousWerefox.keywords(Keywords::TRAMPLE),
        Printed::GuardChange.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::Keyword(&create_role(&MONSTER_ROLE, target())))]),
    ],
)
.creating(&[&MONSTER_ROLE]);
