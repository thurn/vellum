// Generated from the card store by `just card header`: notes go below the end marker.
//! Transforming Flourish {2}{R}
//! Instant
//!
//! Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also
//! copy it. Players may choose new targets for their copies.)
//! Destroy target artifact or creature you don't control. If that permanent is destroyed this way,
//! its controller exiles cards from the top of their library until they exile a nonland card, then
//! they may cast that card without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TransformingFlourish
    .abilities(&[
        Ability::DEMONSTRATE,
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                Filter::Not(&yours()),
            ])))
            .effect(&sequence(&[
                destroy(target()),
                if_then(
                    Condition::Did,
                    &Effect::ExileUntil {
                        player: its_controller(),
                        matching: ExileMatch::Card {
                            filter: nonland(),
                            below: None,
                        },
                        when_found: &may_cast_free(its_controller(), those()),
                    },
                ),
            ])),
    ])
    .wordings(&[Wording::of(1)
        .says_if_destroyed()
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(2, Reference::That(ReferenceNoun::Card))])])
    .card();
