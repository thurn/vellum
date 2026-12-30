// Generated from the card store by `just card header`: notes go below the end marker.
//! Genestealer Locus {3}{U}
//! Creature — Tyranid Human, 3/3
//!
//! Neurotraumal Rod — Whenever a creature attacks you, it gets -1/-0 until end of turn.
//! Whenever a creature attacks one of your opponents, it gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GenestealerLocus
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .attacking(Players::You)
            },
        )
        .effect(&modify(
            that_card(),
            &[Modification::ModifyPt(-1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            }
            .attacking(Players::EachOpponent),
        )
        .effect(&modify(
            that_card(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .flavor_words(&[FlavorWord::new(0, "Neurotraumal Rod")])
    .card();
