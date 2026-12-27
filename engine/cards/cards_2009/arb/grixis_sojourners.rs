// Generated from the card store by `just card header`: notes go below the end marker.
//! Grixis Sojourners {1}{U}{B}{R}
//! Creature — Zombie Ogre, 4/3
//!
//! When you cycle this card and when this creature dies, you may exile target card from a
//! graveyard.
//! Cycling {2}{B} ({2}{B}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = may(you(), &exile(target()));

pub static CARD: CardDef = Printed::GrixisSojourners
    .abilities(&[
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::cycling(mana("{2}{B}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
