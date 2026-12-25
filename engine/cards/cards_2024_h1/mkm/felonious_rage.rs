// Generated from the card store by `just card header`: notes go below the end marker.
//! Felonious Rage {R}
//! Instant
//!
//! Target creature you control gets +2/+0 and gains haste until end of turn. When that creature
//! dies this turn, create a 2/2 white and blue Detective creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::DETECTIVE;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::FeloniousRage
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 0),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Dies, Subject::Carried(Filter::Any))
                .until(Duration::EndOfTurn),
        )
        .effect(&create_tokens(you(), &DETECTIVE, 1)),
    ])
    .card()
    .creating(&[&DETECTIVE]);
