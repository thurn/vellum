// Generated from the card store by `just card header`: notes go below the end marker.
//! Lamentation {5}{B}
//! Creature — Elemental Incarnation, 5/4
//!
//! When this creature enters, destroy target creature an opponent controls. You gain 3 life.
//! Encore {6}{B}{B} ({6}{B}{B}, Exile this card from your graveyard: For each opponent, create a
//! token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread 22a670923fe8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lamentation
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[destroy(target()), gain_life(you(), 3)])),
        Ability::encore(
            mana("{6}{B}{B}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card();
