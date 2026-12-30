// Generated from the card store by `just card header`: notes go below the end marker.
//! Sister of Silence {4}{U}
//! Creature — Human Knight, 3/3
//!
//! Flash
//! Psychic Abomination — When this creature enters, counter target instant spell, sorcery spell,
//! activated ability, or triggered ability.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SisterOfSilence
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::SpellOrAbility,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        ))
        .effect(&counter(target()))])
    .flavor_words(&[FlavorWord::new(0, "Psychic Abomination")])
    .card();
