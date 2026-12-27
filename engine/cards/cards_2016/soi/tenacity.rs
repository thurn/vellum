// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenacity {3}{W}
//! Instant
//!
//! Creatures you control get +1/+1 and gain lifelink until end of turn. Untap those creatures.
//! (Damage dealt by those creatures also causes you to gain that much life.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tenacity
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        ),
        Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
