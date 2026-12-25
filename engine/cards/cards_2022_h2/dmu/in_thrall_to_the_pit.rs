// Generated from the card store by `just card header`: notes go below the end marker.
//! In Thrall to the Pit {3}{R}
//! Sorcery
//!
//! Kicker {2}{B} (You may pay an additional {2}{B} as you cast this spell.)
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. If this spell was kicked, sacrifice that creature at the beginning of the next end
//! step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InThrallToThePit
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Paid(CastingKind::Kicker),
                    &delay_with(1, target()),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::That(ReferenceNoun::Creature)),
    ])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
