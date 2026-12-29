// Generated from the card store by `just card header`: notes go below the end marker.
//! Scholar of Combustion {3}{R}
//! Creature — Human Wizard, 3/2
//!
//! When this creature enters, exile up to one target instant or sorcery card from your graveyard.
//! You may cast that card until the end of your next turn. (You still pay its costs. Timing rules
//! still apply.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScholarOfCombustion
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::INSTANT.union(Types::SORCERY)), yours()]),
        ))
        .effect(&sequence(&[
            exile(target()),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
