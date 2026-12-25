// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinsbaile Courier {2}{W}
//! Creature — Kithkin Soldier, 2/1
//!
//! When this creature enters, put a +1/+1 counter on target creature.
//! Encore {2}{W} ({2}{W}, Exile this card from your graveyard: For each opponent, create a token
//! copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread ffbcf45d7805, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KinsbaileCourier
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::encore(
            mana("{2}{W}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card();
