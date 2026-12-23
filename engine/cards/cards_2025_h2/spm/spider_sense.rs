// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Sense {1}{U}
//! Instant
//!
//! Web-slinging {U} (You may cast this spell for {U} if you also return a tapped creature you
//! control to its owner's hand.)
//! Counter target instant spell, sorcery spell, or triggered ability.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderSense
    .casting(&[CastingOption::keyed(CostKeyword::WebSlinging, mana("{U}"))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::SpellOrTriggeredAbility,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        ))
        .effect(&counter(target()))])
    .card();
