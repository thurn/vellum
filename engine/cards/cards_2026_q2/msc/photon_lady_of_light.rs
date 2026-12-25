// Generated from the card store by `just card header`: notes go below the end marker.
//! Photon, Lady of Light {3}{W}
//! Legendary Creature — Human Hero, 3/3
//!
//! Flying
//! Whenever Photon attacks, exile up to one other target creature you control, then return that
//! card to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (unread 682d8473cc26, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhotonLadyOfLight
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
