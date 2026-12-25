// Generated from the card store by `just card header`: notes go below the end marker.
//! Jade Seedstones {3}{G}
//! Artifact
//!
//! When this artifact enters, distribute three +1/+1 counters among one, two, or three target
//! creatures you control.
//! Craft with creature {5}{G}{G} ({5}{G}{G}, Exile this artifact, Exile a creature you control or a
//! creature card from your graveyard: Return this card transformed under its owner's control. Craft
//! only as a sorcery.)
//!
//! Jadeheart Attendant
//! Artifact Creature — Golem, 7/7
//!
//! When this creature enters, you gain life equal to the mana value of the exiled card used to
//! craft it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::JadeSeedstones,
    PrintedShape::JadeSeedstones,
    &[
        Printed::JadeSeedstones.abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::permanent(creature_you_control()).range(1, 3))
                .effect(&distribute_counters(CounterKind::PlusOne, 3)),
            Ability::craft(Cost::of(
                mana("{5}{G}{G}"),
                &CostPart::craft(Chosen::materials(creature(), Measure::Count(1))),
            )),
        ]),
        Printed::JadeheartAttendant.abilities(&[when_enters(&Effect::GainLife {
            player: you(),
            amount: Amount::ManaValue(Objects::ExiledWithThis),
        })]),
    ],
);
