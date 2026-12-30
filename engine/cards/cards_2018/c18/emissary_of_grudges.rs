// Generated from the card store by `just card header`: notes go below the end marker.
//! Emissary of Grudges {5}{R}
//! Creature — Efreet, 6/5
//!
//! Flying, haste
//! As this creature enters, secretly choose an opponent.
//! Reveal the player you chose: Choose new targets for target spell or ability if it's controlled
//! by the chosen player and if it targets you or a permanent you control. Activate only once.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If it's controlled by the chosen player and if it targets you or a permanent you control", read
/// as the ability resolves.
const AIMED_AT_YOU: Condition = Condition::Is(
    target(),
    Filter::All(&[
        Filter::Whose(&Players::Chosen),
        Filter::Targets {
            what: &Recipients::Both(Players::You, permanents(Filter::Whose(&Players::You))),
            only: false,
        },
    ]),
);

pub static CARD: CardDef = Printed::EmissaryOfGrudges
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::replacing(&Replacement::CHOOSE_OPPONENT_SECRETLY),
        Ability::activated(Cost::of_parts(&[CostPart::REVEAL_CHOSEN_OPPONENT]))
            .target(&TargetSpec::spell_or_ability())
            .effect(&if_then(
                AIMED_AT_YOU,
                &Effect::OnStack(StackEffect::ChangeTargets {
                    of: target(),
                    how: TargetChange::ChooseNew,
                }),
            ))
            .activate_only_once(),
    ])
    .card();
