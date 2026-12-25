// Generated from the card store by `just card header`: notes go below the end marker.
//! Jamie McCrimmon {2}{G}
//! Legendary Creature — Human Warrior, 2/2
//!
//! Trample
//! Whenever you cast a historic spell, Jamie McCrimmon gets +X/+X until end of turn, where X is
//! that spell's mana value. (Artifacts, legendaries, and Sagas are historic.)
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (unread a7dacd7a5118, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JamieMccrimmon
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::ManaValue(Objects::TriggeredOn),
                    &Amount::ManaValue(Objects::TriggeredOn),
                )],
                Duration::EndOfTurn,
            )),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Spell))])])
    .card();
