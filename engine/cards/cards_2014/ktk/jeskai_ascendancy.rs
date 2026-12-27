// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Ascendancy {U}{R}{W}
//! Enchantment
//!
//! Whenever you cast a noncreature spell, creatures you control get +1/+1 until end of turn. Untap
//! those creatures.
//! Whenever you cast a noncreature spell, you may draw a card. If you do, discard a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiAscendancy
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        ])),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
