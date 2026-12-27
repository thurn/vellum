// Generated from the card store by `just card header`: notes go below the end marker.
//! Alesha, Who Smiles at Death {2}{R}
//! Legendary Creature — Human Warrior, 3/2
//!
//! First strike
//! Whenever Alesha attacks, you may pay {W/B}{W/B}. If you do, return target creature card with
//! power 2 or less from your graveyard to the battlefield tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

pub static CARD: CardDef = Printed::AleshaWhoSmilesAtDeath
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Owned(&Players::You),
            power_at_most(2),
        ])))
        // Its power is compared only while it is a target in the graveyard. It enters attacking
        // a defender its controller chooses, and was never declared as an attacker
        // ([CR 508.4]), so nothing that watches for an attack triggers.
        //
        // [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
        .effect(&sequence(&[
            Effect::MayPay {
                player: you(),
                cost: Cost::mana(mana("{W/B}{W/B}")),
            },
            if_then(
                if_you_do(),
                &put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: None,
                    tapped: true,
                    linked: false,
                    attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ),
        ]))])
    .card();
