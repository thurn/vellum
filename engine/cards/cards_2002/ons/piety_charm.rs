// Generated from the card store by `just card header`: notes go below the end marker.
//! Piety Charm {W}
//! Instant
//!
//! Choose one —
//! • Destroy target Aura attached to a creature.
//! • Target Soldier creature gets +2/+2 until end of turn.
//! • Creatures you control gain vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature", as the Aura's host.
const CREATURES: Objects = permanents(creature());

pub static CARD: CardDef = Printed::PietyCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&CREATURES),
            ]))],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Soldier),
            ]))],
        ),
        Mode::new(
            &modify(
                permanents(creature_you_control()),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
