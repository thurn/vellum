// Generated from the card store by `just card header`: notes go below the end marker.
//! Donatello, Gadget Master {2}{U}
//! Legendary Creature — Mutant Ninja Turtle, 3/2
//!
//! Sneak {1}{U} (You may cast this spell for {1}{U} if you also return an unblocked attacker you
//! control to hand during the declare blockers step. He enters tapped and attacking.)
//! Whenever Donatello deals combat damage to a player, create a token that's a copy of target
//! artifact you control.
// End of the generated card header.
// Provisional (unread 797637575c52, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DonatelloGadgetMaster
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&create_copy(you(), target())),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{1}{U}"))])
    .card();
