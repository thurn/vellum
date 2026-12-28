// Generated from the card store by `just card header`: notes go below the end marker.
//! Vow to Erebor {1}{W}
//! Instant
//!
//! Untap target creature you control. It gets +2/+2 until end of turn. If it's a Dwarf, you may
//! attach an Equipment you control to it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::VowToErebor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Subtype(Subtype::Dwarf),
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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
