// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of the Mists {2}{U}
//! Creature — Human Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! When this creature enters, you may pay {U}. If you don't, destroy target Knight and it can't be
//! regenerated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfTheMists
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Knight),
            ))
            .effect(&sequence(&[
                may_pay(you(), mana("{U}")),
                if_then(
                    Condition::Not(&Condition::Did),
                    &destroy_without_regeneration(target()),
                ),
            ])),
        Ability::flanking(),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop, Join::And])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
