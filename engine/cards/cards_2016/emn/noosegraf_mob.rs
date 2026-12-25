// Generated from the card store by `just card header`: notes go below the end marker.
//! Noosegraf Mob {4}{B}{B}
//! Creature — Zombie, 0/0
//!
//! This creature enters with five +1/+1 counters on it.
//! Whenever a player casts a spell, remove a +1/+1 counter from this creature. If you do, create a
//! 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (unread 99068c67063f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Noosegraf Mob
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::NoosegrafMob
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(5),
        )),
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any)).effect(&sequence(&[
            remove_counters(this(), CounterKind::PlusOne, 1),
            if_then(Condition::Did, &create_tokens(you(), &ZOMBIE, 1)),
        ])),
    ])
    .card()
    .creating(&[&ZOMBIE]);
