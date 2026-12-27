// Generated from the card store by `just card header`: notes go below the end marker.
//! Nameless Inversion {1}{B}
//! Kindred Instant — Shapeshifter
//!
//! Changeling (This card is every creature type.)
//! Target creature gets +3/-3 and loses all creature types until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NamelessInversion
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, -3),
                Modification::LoseCreatureTypes,
            ],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INVERSION: &str = Card::NamelessInversion;
    const WURM: &str = Card::CrawWurm;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a Wurm that survives is no Wurm until the turn ends")
                .battlefield(P0, &[Card::Swamp, Card::Swamp])
                .battlefield(P1, &[WURM])
                .hand(P0, &[INVERSION])
                .actions(&[
                    ME.casts(INVERSION),
                    Resolve,
                    THEM.pt(WURM, 9, 1),
                    THEM.has_subtype(WURM, Subtype::Wurm, false),
                    advance_to(2, TurnStep::Upkeep),
                    THEM.pt(WURM, 6, 4),
                    THEM.has_subtype(WURM, Subtype::Wurm, true),
                ]),
        ];
}
