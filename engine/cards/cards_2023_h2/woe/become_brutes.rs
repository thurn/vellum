// Generated from the card store by `just card header`: notes go below the end marker.
//! Become Brutes {1}{R}
//! Sorcery
//!
//! One or two target creatures each gain haste until end of turn. For each of those creatures,
//! create a Monster Role token attached to it. (If you control another Role on it, put that one
//! into the graveyard. Enchanted creature gets +1/+1 and has trample.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{MONSTER_ROLE, create_role};

pub static CARD: CardDef = Printed::BecomeBrutes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            for_each_object(
                target(),
                &Effect::Keyword(&create_role(&MONSTER_ROLE, Objects::Each)),
            ),
        ]))])
    .card()
    .creating(&[&MONSTER_ROLE]);
