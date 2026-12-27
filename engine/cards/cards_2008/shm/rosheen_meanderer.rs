// Generated from the card store by `just card header`: notes go below the end marker.
//! Rosheen Meanderer {3}{R/G}
//! Legendary Creature — Giant Shaman, 4/4
//!
//! {T}: Add {C}{C}{C}{C}. Spend this mana only on costs that contain {X}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COSTS_WITH_X: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::CostsWithX,
    rider: None,
};

pub static CARD: CardDef = Printed::RosheenMeanderer
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 4)).spent_only(&COSTS_WITH_X),
    ])
    .card();
