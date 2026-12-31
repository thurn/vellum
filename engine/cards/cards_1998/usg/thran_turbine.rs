// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Turbine {1}
//! Artifact
//!
//! At the beginning of your upkeep, you may add {C}{C}. This mana can't be spent to cast spells.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This mana can't be spent to cast spells": it pays for everything else.
static NO_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: None,
};

pub static CARD: CardDef = Printed::ThranTurbine
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &add_restricted_mana_of_kind(you(), ManaColor::Colorless, Amount::Fixed(2), &NO_SPELLS),
        )),
    ])
    .card();
