// Generated from the card store by `just card header`: notes go below the end marker.
//! Jund Sojourners {B}{R}{G}
//! Creature — Lizard Shaman, 3/2
//!
//! When you cycle this card and when this creature dies, you may have it deal 1 damage to any
//! target.
//! Cycling {2}{R} ({2}{R}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = may(you(), &deal_damage_to_any_target(1));

pub static CARD: CardDef = Printed::JundSojourners
    .abilities(&[
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::any_target())
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::cycling(mana("{2}{R}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
