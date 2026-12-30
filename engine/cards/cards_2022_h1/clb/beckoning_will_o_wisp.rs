// Generated from the card store by `just card header`: notes go below the end marker.
//! Beckoning Will-o'-Wisp {2}{W}
//! Creature — Spirit, 1/3
//!
//! Flying
//! Lure the Unwary — At the beginning of combat on your turn, choose an opponent.
//! Creatures attacking the last chosen player get +1/+0.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeckoningWillOWisp
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                choose_value(you(), ChosenKind::Opponent),
                Effect::LinkChosen,
            ]),
        ),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::AttackingPlayer(&Players::Chosen),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Lure the Unwary")])
    .card();
