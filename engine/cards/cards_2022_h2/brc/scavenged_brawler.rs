// Generated from the card store by `just card header`: notes go below the end marker.
//! Scavenged Brawler {6}
//! Artifact Creature — Construct, 4/4
//!
//! Flying, vigilance, trample, lifelink
//! {5}, Exile this card from your graveyard: Choose target creature. Put four +1/+1 counters, a
//! flying counter, a vigilance counter, a trample counter, and a lifelink counter on that creature.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScavengedBrawler
    .keywords(
        Keywords::FLYING
            .union(Keywords::LIFELINK)
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::This(CostAction::Exile)]))
            .as_a_sorcery()
            .in_graveyard()
            .target(&TargetSpec::creature())
            .effect(&add_counter_kinds(
                target(),
                &[
                    (CounterKind::PlusOne, 4),
                    (CounterKind::Flying, 1),
                    (CounterKind::Vigilance, 1),
                    (CounterKind::Trample, 1),
                    (CounterKind::Lifelink, 1),
                ],
            )),
    ])
    .wordings(&[Wording::of(0)
        .says_target_first()
        .refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
