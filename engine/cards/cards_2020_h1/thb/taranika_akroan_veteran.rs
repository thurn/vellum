// Generated from the card store by `just card header`: notes go below the end marker.
//! Taranika, Akroan Veteran {1}{W}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Vigilance
//! Whenever Taranika attacks, untap another target creature you control. Until end of turn, that
//! creature has base power and toughness 4/4 and gains indestructible.
// End of the generated card header.
// Provisional (unread 2bff79441bcf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaranikaAkroanVeteran
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
