// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Rebuttal {1}{U}
//! Instant
//!
//! Counter target instant or sorcery spell that targets you.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, you may
//! copy the spell countered this way. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicRebuttal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                Filter::Targets {
                    what: &Recipients::Players(Players::You),
                    only: false,
                },
            ]),
        ))
        .effect(&counter_then_may_copy(
            target(),
            &Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                )),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
        ))])
    .flavor_words(&[FlavorWord::last(0, "Spell mastery")])
    .card();
