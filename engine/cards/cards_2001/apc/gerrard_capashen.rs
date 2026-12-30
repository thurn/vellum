// Generated from the card store by `just card header`: notes go below the end marker.
//! Gerrard Capashen {3}{W}{W}
//! Legendary Creature — Human Soldier, 3/4
//!
//! At the beginning of your upkeep, you gain 1 life for each card in target opponent's hand.
//! {3}{W}: Tap target creature. Activate only if Gerrard Capashen is attacking.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GerrardCapashen
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&Effect::GainLife {
                player: you(),
                amount: Amount::Count(&hand_of(&target_player())),
            }),
        Ability::activated(Cost::mana(mana("{3}{W}")))
            .only_if(&Condition::Is(this(), Filter::Attacking))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
