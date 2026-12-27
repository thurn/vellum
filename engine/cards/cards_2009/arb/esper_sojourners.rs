// Generated from the card store by `just card header`: notes go below the end marker.
//! Esper Sojourners {W}{U}{B}
//! Artifact Creature — Vedalken Wizard, 2/3
//!
//! When you cycle this card and when this creature dies, you may tap or untap target permanent.
//! Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = may(
    you(),
    &if_else(
        Condition::Is(target(), Filter::Tapped),
        &Effect::Untap(target()),
        &Effect::Tap(target()),
    ),
);

pub static CARD: CardDef = Printed::EsperSojourners
    .abilities(&[
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::cycling(mana("{2}{U}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
