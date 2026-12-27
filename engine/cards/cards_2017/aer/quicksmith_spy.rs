// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksmith Spy {3}{U}
//! Creature — Human Artificer, 2/3
//!
//! When this creature enters, target artifact you control gains "{T}: Draw a card" for as long as
//! you control this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuicksmithSpy
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::WhileSource(SourceBound::YOU_CONTROL),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .grants(&[Ability::activated(Cost::TAP).effect(&draw(you(), 1))])
    .card();
