// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault Guardsman {5}{W}
//! Artifact Creature — Human Advisor, 3/4
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! When this creature enters, exile target artifact or creature an opponent controls until this
//! creature leaves the battlefield.
// End of the generated card header.
// Provisional (unread bdd93f86000b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VaultGuardsman
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&exile_until_this_leaves(target()))])
    .card();
