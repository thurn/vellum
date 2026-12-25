// Generated from the card store by `just card header`: notes go below the end marker.
//! Zealous Conscripts {4}{R}
//! Creature — Human Warrior, 3/3
//!
//! Haste
//! When this creature enters, gain control of target permanent until end of turn. Untap that
//! permanent. It gains haste until end of turn.
// End of the generated card header.
// Provisional (unread f1d4c9e460dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZealousConscripts
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Permanent)),
        (2, Reference::It),
    ])])
    .card();
