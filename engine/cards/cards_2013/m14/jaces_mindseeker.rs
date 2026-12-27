// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Mindseeker {4}{U}{U}
//! Creature — Fish Illusion, 4/4
//!
//! Flying
//! When this creature enters, target opponent mills five cards. You may cast an instant or sorcery
//! spell from among them without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSTANT_OR_SORCERY: Filter =
    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]);

pub static CARD: CardDef = Printed::JacesMindseeker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            mill(target_player(), 5),
            may_cast_on(you(), those(), &CastTerms::FREE.spells(&INSTANT_OR_SORCERY)),
        ]))])
    .card();
