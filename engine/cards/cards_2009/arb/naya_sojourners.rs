// Generated from the card store by `just card header`: notes go below the end marker.
//! Naya Sojourners {2}{R}{G}{W}
//! Creature — Elf Shaman, 5/3
//!
//! When you cycle this card and when this creature dies, you may put a +1/+1 counter on target
//! creature.
//! Cycling {2}{G} ({2}{G}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = may(you(), &add_counters(target(), CounterKind::PlusOne, 1));

pub static CARD: CardDef = Printed::NayaSojourners
    .abilities(&[
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::creature())
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::creature())
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::cycling(mana("{2}{G}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
