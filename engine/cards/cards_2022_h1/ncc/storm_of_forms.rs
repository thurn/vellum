// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm of Forms {3}{U}
//! Instant
//!
//! When you cast this spell, copy it for each kind of counter among permanents you control. You may
//! choose new targets for the copies.
//! Return target nonland permanent to its owner's hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each kind of counter among permanents you control."
const KINDS: Amount = Amount::Distinct(Quality::CounterKind, &permanents(yours()));

pub static CARD: CardDef = Printed::StormOfForms
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&copy_spell_times(this(), KINDS)),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
