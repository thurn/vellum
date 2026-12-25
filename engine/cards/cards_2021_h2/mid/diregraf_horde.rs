// Generated from the card store by `just card header`: notes go below the end marker.
//! Diregraf Horde {4}{B}
//! Creature — Zombie, 3/4
//!
//! When this creature enters, create two 2/2 black Zombie creature tokens with decayed. When you
//! do, exile up to two target cards from graveyards. (A creature with decayed can't block. When it
//! attacks, sacrifice it at end of combat.)
// End of the generated card header.
// Provisional (unread 4d84651851df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

pub static CARD: CardDef = Printed::DiregrafHorde
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &ZOMBIE_DECAYED, 2),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&exile(target())),
    ])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);
