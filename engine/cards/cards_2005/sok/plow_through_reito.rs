// Generated from the card store by `just card header`: notes go below the end marker.
//! Plow Through Reito {1}{W}
//! Instant — Arcane
//!
//! Sweep — Return any number of Plains you control to their owner's hand. Target creature gets
//! +1/+1 until end of turn for each Plains returned this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::PlowThroughReito
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            sequence(&[
                Effect::ChooseCards {
                    player: you(),
                    among: cards_in(Zone::Battlefield, &you(), Filter::Subtype(Subtype::Plains)),
                    count: Amount::Fixed(u8::MAX),
                    limit: PickLimit::UpTo,
                    prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
                },
                return_to_hand(those()),
            ]),
            modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::ThatMany,
                    &Amount::ThatMany,
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Sweep")])
    .card();
