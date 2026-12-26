// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Overseer {2}{R}
//! Creature — Human Warrior, 3/1
//!
//! Kicker {3}{R} (You may pay an additional {3}{R} as you cast this spell.)
//! Haste
//! When this creature enters, if it was kicked, gain control of target creature until end of turn.
//! Untap that creature. It gains haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonOverseer
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Creature)),
        (3, Reference::It),
    ])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
