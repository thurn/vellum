// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Lyre {3}
//! Artifact
//!
//! Sacrifice this artifact: Flip a coin. If you win the flip, this artifact deals damage to target
//! opponent or planeswalker equal to the number of creatures you control. If you lose the flip,
//! this artifact deals damage to you equal to the number of creatures that opponent or that
//! planeswalker's controller controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static YOURS: Objects = permanents(creature_you_control());
static THEIRS: Objects = permanents_controlled_by(
    &Players::TargetOrController(SpecIx::new(0)),
    Filter::Types(Types::CREATURE),
);

pub static CARD: CardDef = Printed::GoblinLyre
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&sequence(&[
                flip_coin(you()),
                if_else(
                    if_you_win_the_flip(),
                    &Effect::DealDamage {
                        to: Recipients::target(SpecIx::new(0)),
                        amount: Amount::Count(&YOURS),
                    },
                    &Effect::DealDamage {
                        to: Recipients::Players(you()),
                        amount: Amount::Count(&THEIRS),
                    },
                ),
            ])),
    ])
    .card();
