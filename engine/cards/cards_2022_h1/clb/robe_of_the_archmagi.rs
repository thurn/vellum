// Generated from the card store by `just card header`: notes go below the end marker.
//! Robe of the Archmagi {2}{U}
//! Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage to a player, you draw that many cards.
//! Equip {4}
//! Equip Shaman, Warlock, or Wizard {1}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "Equip Shaman, Warlock, or Wizard": a creature you control of any of the three types.
static CASTER_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Shaman),
        Filter::Subtype(Subtype::Warlock),
        Filter::Subtype(Subtype::Wizard),
    ]),
]))];

pub static CARD: CardDef = Printed::RobeOfTheArchmagi
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
        Ability::equip(mana("{4}")),
        Ability::equip_quality(&CASTER_YOU_CONTROL, mana("{1}")),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .card();
