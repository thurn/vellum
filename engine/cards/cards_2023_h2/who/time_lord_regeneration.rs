// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Lord Regeneration {U}
//! Instant
//!
//! Until end of turn, target Time Lord you control gains "When this creature dies, reveal cards
//! from the top of your library until you reveal a Time Lord creature card. Put that card onto the
//! battlefield and the rest on the bottom of your library in a random order."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeLordRegeneration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Subtype(Subtype::TimeLord), yours()]),
        ))
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .grants(&[
        Ability::triggered(&Trigger::DIES).effect(&reveal_until_then(
            you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::TimeLord),
            ]),
            &Revealed {
                found: PutTo::Battlefield { tapped: false },
                rest: LibraryRest::Bottom(LibraryOrder::Random),
                matches: 1,
            },
        )),
    ])
    .card();
