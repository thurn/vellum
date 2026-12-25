// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander Sofia Daguerre {3}{W}
//! Legendary Creature — Human Pilot, 1/3
//!
//! Flash
//! Crash Landing — When Commander Sofia Daguerre enters, destroy up to one target legendary
//! permanent. That permanent's controller creates a Junk token. (It's an artifact with "{T},
//! Sacrifice this token: Exile the top card of your library. You may play that card this turn.
//! Activate only as a sorcery.")
// End of the generated card header.
// Provisional (unread 0e975e4db637, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;

pub static CARD: CardDef = Printed::CommanderSofiaDaguerre
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Supertypes(Supertypes::LEGENDARY),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(controller_of(nth_target(0)), &JUNK, 1),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Permanent))])])
    .flavor_words(&[FlavorWord::new(0, "Crash Landing")])
    .card()
    .creating(&[&JUNK]);
