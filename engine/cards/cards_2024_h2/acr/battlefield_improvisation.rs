// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefield Improvisation {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If that creature is attacking, you may attach any
//! number of Equipment you control to it.
// End of the generated card header.
// Provisional (unread 949d1b2334c8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BattlefieldImprovisation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(Objects::Target(SpecIx::new(0)), Filter::Attacking),
                &may(
                    you(),
                    &sequence(&[
                        choose_any_number(
                            you(),
                            permanents(Filter::All(&[
                                Filter::Subtype(Subtype::Equipment),
                                Filter::Whose(&Players::You),
                            ])),
                            Prompt::new(Purpose::AttachEach),
                        ),
                        attach(those(), target()),
                    ]),
                ),
            ),
        ]))])
    .card();
