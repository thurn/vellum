// Generated from the card store by `just card header`: notes go below the end marker.
//! Azog, Moria's Ruin {2}{B}
//! Legendary Creature — Goblin Soldier, 1/3
//!
//! When Azog enters, destroy up to one other target creature. Its controller amasses Goblins X,
//! where X is that creature's power. If you controlled that creature, draw a card. (To amass
//! Goblins X, that player puts X +1/+1 counters on an Army they control. It's also a Goblin. If
//! they don't control an Army, they create a 0/0 black Goblin Army creature token first.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{GOBLIN_ARMY, GOBLINS};

pub static CARD: CardDef = Printed::AzogMoriasRuin
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()).other())
        .effect(&sequence(&[
            destroy(target()),
            Effect::Amass {
                player: Players::ControllerOf(target()),
                army: GOBLINS,
                count: Amount::Power(target()),
            },
            if_then(
                Condition::WasControlledBy(target(), &Players::You),
                &draw(you(), 1),
            ),
        ]))])
    .card()
    .creating(&[&GOBLIN_ARMY]);
