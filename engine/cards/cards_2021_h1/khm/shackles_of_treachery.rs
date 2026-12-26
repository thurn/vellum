// Generated from the card store by `just card header`: notes go below the end marker.
//! Shackles of Treachery {2}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. Until end of turn, it
//! gains haste and "Whenever this creature deals damage, destroy target Equipment attached to it."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::ShacklesOfTreachery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .grants(&[Ability::triggered(
        &const { Trigger::deals_damage(Subject::This, Dealing::Any, DealtTo::Anything) },
    )
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Subtype(Subtype::Equipment),
            Filter::AttachedTo(&Objects::This),
        ]),
    ))
    .effect(&destroy(target()))])
    .card();
