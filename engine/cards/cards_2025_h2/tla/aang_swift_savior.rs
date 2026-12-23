// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang, Swift Savior {1}{W}{U}
//! Legendary Creature — Human Avatar Ally, 2/3
//!
//! Flash
//! Flying
//! When Aang enters, airbend up to one other target creature or spell. (Exile it. While it's
//! exiled, its owner may cast it for {2} rather than its mana cost.)
//! Waterbend {8}: Transform Aang.
//!
//! Aang and La, Ocean's Fury
//! Legendary Creature — Avatar Spirit Ally, 5/5
//!
//! Reach, trample
//! Whenever Aang and La attack, put a +1/+1 counter on each tapped creature you control.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AangSwiftSavior,
    PrintedShape::AangSwiftSavior,
    &[
        Printed::AangSwiftSavior
            .keywords(Keywords::FLASH.union(Keywords::FLYING))
            .abilities(&[
                when_enters(&airbend(target())).target(
                    &TargetSpec::up_to_one(
                        TargetKind::SpellOrPermanent,
                        Filter::AnyOf(&[creature(), Filter::InZone(Zone::Stack)]),
                    )
                    .other(),
                ),
                Ability::activated(Cost::of(ManaCost::generic(8), &[CostPart::waterbend(8)]))
                    .effect(&transform(this())),
            ]),
        Printed::AangAndLaOceansFury
            .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
            .abilities(&[whenever_attacks(&add_counters(
                permanents(Filter::All(&[creature(), Filter::Tapped, yours()])),
                CounterKind::PlusOne,
                1,
            ))]),
    ],
);
