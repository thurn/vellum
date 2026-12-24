// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Totem {3}{G}
//! Creature — Plant Elemental, 2/3
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! When this creature enters, you may put a +1/+1 counter on another target creature.
// End of the generated card header.
// Provisional (unread 79ae313b5017, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingTotem
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&may(
            you(),
            &add_counters(target(), CounterKind::PlusOne, 1),
        ))])
    .card();
