// Generated from the card store by `just card header`: notes go below the end marker.
//! Resolute Strike {W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If it's a Warrior, you may attach an Equipment you
//! control to it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ResoluteStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Subtype(Subtype::Warrior),
                ),
                &sequence(&[
                    may_choose(
                        you(),
                        permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Equipment),
                            Filter::Whose(&Players::You),
                        ])),
                        Prompt::new(Purpose::AttachWhich).most(1),
                    ),
                    attach(those(), target()),
                ]),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
