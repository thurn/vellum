// Generated from the card store by `just card header`: notes go below the end marker.
//! The Neutrinos {2}{R}{W}
//! Legendary Creature — Elf Rebel, 2/4
//!
//! Flying
//! Alliance — Whenever another creature you control enters, The Neutrinos get +1/+0 until end of
//! turn.
//! Whenever The Neutrinos attack, exile up to one target creature you own, then return it to the
//! battlefield under your control tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Defenders, PutOnto};

const ANOTHER_CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[creature(), yours()])),
);

pub static CARD: CardDef = Printed::TheNeutrinos
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&ANOTHER_CREATURE_ENTERS).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        whenever_attacks(&sequence(&[
            exile(target()),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: Some(you()),
                tapped: true,
                linked: false,
                attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ]))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Owned(&Players::You)]),
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
