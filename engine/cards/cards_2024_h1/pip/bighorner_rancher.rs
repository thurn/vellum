// Generated from the card store by `just card header`: notes go below the end marker.
//! Bighorner Rancher {4}{G}
//! Creature — Human Ranger, 2/5
//!
//! Vigilance
//! {T}: Add an amount of {G} equal to the greatest power among creatures you control.
//! Sacrifice this creature: You gain life equal to the greatest toughness among other creatures you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BighornerRancher
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Green,
                Amount::Greatest(Stat::Power, &permanents(creature_you_control())),
            )],
        ),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Greatest(
                Stat::Toughness,
                &Objects::Other(&permanents(creature_you_control())),
            ),
        }),
    ])
    .card();
