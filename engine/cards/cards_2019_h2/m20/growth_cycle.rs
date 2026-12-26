// Generated from the card store by `just card header`: notes go below the end marker.
//! Growth Cycle {1}{G}
//! Instant
//!
//! Target creature gets +3/+3 until end of turn. It gets an additional +2/+2 until end of turn for
//! each card named Growth Cycle in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrowthCycle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Times(
                        2,
                        &Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::Named("Growth Cycle"),
                        )),
                    ),
                    &Amount::Times(
                        2,
                        &Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::Named("Growth Cycle"),
                        )),
                    ),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (1, Reference::Name)])])
    .card();
