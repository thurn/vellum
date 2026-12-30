// Generated from the card store by `just card header`: notes go below the end marker.
//! Volo, Itinerant Scholar {2}{U}
//! Legendary Creature — Human Wizard, 2/3
//!
//! When Volo enters, create Volo's Journal, a legendary colorless Book artifact token with hexproof
//! and "Whenever you cast a creature spell, note one of its creature types that hasn't been noted
//! for Volo's Journal."
//! {2}, {T}: Draw a card for each creature type noted for target permanent you control named Volo's
//! Journal.
//! Choose a Background
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static JOURNAL: CardDef = Token::VolosJournal
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, creature()))
            .effect(&note_unnoted_type_of(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (1, Reference::Name)])])
    .card();

pub static CARD: CardDef = Printed::VoloItinerantScholar
    .abilities(&[
        when_enters(&create_tokens(you(), &JOURNAL, 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Named("Volo's Journal"), yours()]),
            ))
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::NotedTypes(target()),
            }),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card()
    .creating(&[&JOURNAL]);
