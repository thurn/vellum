// Generated from the card store by `just card header`: notes go below the end marker.
//! Helm of the Host {4}
//! Legendary Artifact — Equipment
//!
//! At the beginning of combat on your turn, create a token that's a copy of equipped creature,
//! except the token isn't legendary. That token gains haste.
//! Equip {5}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HelmOfTheHost
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                create_copy_except(you(), Objects::AttachedTo, ExceptIx::new(0)),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
            ]),
        ),
        Ability::equip(mana("{5}")),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::The(ReferenceNoun::Token)),
        (2, Reference::That(ReferenceNoun::Token)),
    ])])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();
