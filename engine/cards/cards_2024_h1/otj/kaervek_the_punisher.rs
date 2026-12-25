// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaervek, the Punisher {1}{B}{B}
//! Legendary Creature — Human Warlock, 3/3
//!
//! Whenever you commit a crime, exile up to one target black card from your graveyard and copy it.
//! You may cast the copy. If you do, you lose 2 life. (Targeting opponents, anything they control,
//! and/or cards in their graveyards is a crime. Copies of permanent spells become tokens.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KaervekThePunisher
    .abilities(&[Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Colors(Colors::BLACK), yours()]),
        ))
        .effect(&sequence(&[
            exile(target()),
            // The copy is cast for its costs: the text does not make it free.
            Effect::MayCast {
                player: Players::You,
                card: those(),
                terms: &CastTerms::PLAIN,
                free_below: None,
                copy: true,
                face: CastFace::Up,
                within_x: false,
                any_number: false,
                instead: None,
            },
            if_then(if_you_do(), &lose_life(you(), 2)),
        ]))])
    .card();
