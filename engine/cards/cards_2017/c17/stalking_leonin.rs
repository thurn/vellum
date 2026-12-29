// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalking Leonin {2}{W}
//! Creature — Cat Archer, 3/3
//!
//! When this creature enters, secretly choose an opponent.
//! Reveal the player you chose: Exile target creature that's attacking you if it's controlled by
//! the chosen player. Activate only once.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalkingLeonin
    .abilities(&[
        when_enters(&Effect::Choice(ChoiceEffect::RememberOpponentSecretly)),
        Ability::activated(Cost::of_parts(&[CostPart::REVEAL_CHOSEN_OPPONENT]))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::AttackingPlayer(&Players::You),
            ])))
            .effect(&if_then(
                Condition::Is(target(), Filter::Whose(&Players::Chosen)),
                &exile(target()),
            ))
            .activate_only_once(),
    ])
    .card();
