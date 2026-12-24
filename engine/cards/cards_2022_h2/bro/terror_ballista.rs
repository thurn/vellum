// Generated from the card store by `just card header`: notes go below the end marker.
//! Terror Ballista {7}
//! Artifact Creature — Construct, 5/3
//!
//! Menace
//! Whenever this creature attacks, you may sacrifice another creature. When you do, destroy target
//! creature an opponent controls.
//! Unearth {3}{B}{B} ({3}{B}{B}: Return this card from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step or if it would leave the battlefield.
//! Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (unread cab9e3f2ef58, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerrorBallista
    .keywords(Keywords::MENACE)
    .abilities(&[
        whenever_attacks(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::unearth(mana("{3}{B}{B}"), 3),
        Ability::unearth_exile(),
    ])
    .card();
