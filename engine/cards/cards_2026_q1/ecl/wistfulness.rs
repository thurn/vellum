// Generated from the card store by `just card header`: notes go below the end marker.
//! Wistfulness {3}{G/U}{G/U}
//! Creature — Elemental Incarnation, 6/5
//!
//! When this creature enters, if {G}{G} was spent to cast it, exile target artifact or enchantment
//! an opponent controls.
//! When this creature enters, if {U}{U} was spent to cast it, draw two cards, then discard a card.
//! Evoke {G/U}{G/U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wistfulness
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::SpentMana(mana("{G}{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ]),
            ))
            .effect(&exile(target())),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::SpentMana(mana("{U}{U}")))
            .effect(&sequence(&[draw(you(), 2), discard(you(), 1)])),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{G/U}{G/U}"),
        parts: &[],
    }])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1)
            .joined(&[Join::Then])
            .refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
