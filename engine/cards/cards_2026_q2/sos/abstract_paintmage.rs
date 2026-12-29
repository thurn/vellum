// Generated from the card store by `just card header`: notes go below the end marker.
//! Abstract Paintmage {U}{U/R}{R}
//! Creature — Djinn Sorcerer, 2/2
//!
//! At the beginning of your first main phase, add {U}{R}. Spend this mana only to cast instant and
//! sorcery spells.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSTANTS_AND_SORCERIES: ManaRestriction = ManaRestriction {
    cast: instant_or_sorcery(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

const fn one(color: ManaColor) -> Effect {
    add_restricted_mana_of_kind(you(), color, Amount::Fixed(1), &INSTANTS_AND_SORCERIES)
}

pub static CARD: CardDef = Printed::AbstractPaintmage
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .effect(&sequence(&[one(ManaColor::Blue), one(ManaColor::Red)])),
    ])
    .card();
