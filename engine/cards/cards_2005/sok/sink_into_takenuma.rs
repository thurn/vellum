// Generated from the card store by `just card header`: notes go below the end marker.
//! Sink into Takenuma {3}{B}
//! Sorcery — Arcane
//!
//! Sweep — Return any number of Swamps you control to their owner's hand. Target player discards a
//! card for each Swamp returned this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::SinkIntoTakenuma
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            sequence(&[
                Effect::ChooseCards {
                    player: you(),
                    among: cards_in(Zone::Battlefield, &you(), Filter::Subtype(Subtype::Swamp)),
                    count: Amount::Fixed(u8::MAX),
                    limit: PickLimit::UpTo,
                    prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
                },
                return_to_hand(those()),
            ]),
            Effect::Discard {
                player: target_player(),
                count: Amount::ThatMany,
            },
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Sweep")])
    .card();
