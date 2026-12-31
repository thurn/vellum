// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyramids {6}
//! Artifact
//!
//! {2}: Choose one —
//! • Destroy target Aura attached to a land.
//! • The next time target land would be destroyed this turn, remove all damage marked on it
//! instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::effect::NextTime;

const LANDS: Objects = permanents(land());

pub static CARD: CardDef = Printed::Pyramids
    .abilities(&[Ability::activated_modal(
        Cost::mana(mana("{2}")),
        &Modal::choose_one(&[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&LANDS),
                ]))],
            ),
            Mode::new(
                &Effect::Keyword(&KeywordEffect::NextTime(NextTime::SurviveDestruction(
                    target(),
                ))),
                &[TargetSpec::permanent(land())],
            ),
        ]),
    )])
    .card();
