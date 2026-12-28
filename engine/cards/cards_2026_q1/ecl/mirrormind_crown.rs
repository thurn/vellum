// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrormind Crown {4}
//! Artifact — Equipment
//!
//! As long as this Equipment is attached to a creature, the first time you would create one or more
//! tokens each turn, you may instead create that many tokens that are copies of equipped creature.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This Equipment is attached to a creature."
const ATTACHED: Condition = Condition::Is(Objects::AttachedTo, creature());

pub static CARD: CardDef = Printed::MirrormindCrown
    .abilities(&[
        Ability::replacing(
            &Replacement::tokens_created(
                Players::You,
                Rewrite::MayCreateCopiesOf(Objects::AttachedTo),
            )
            .first_each_turn(),
        )
        .only_if(&ATTACHED),
        Ability::equip(mana("{2}")),
    ])
    .card();
