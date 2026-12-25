// Generated from the card store by `just card header`: notes go below the end marker.
//! Dr. Madison Li {U}{R}{W}
//! Legendary Creature — Human Scientist, 2/3
//!
//! Whenever you cast an artifact spell, you get {E} (an energy counter).
//! {T}, Pay {E}: Target creature gets +1/+0 and gains trample and haste until end of turn.
//! {T}, Pay {E}{E}{E}: Draw a card.
//! {T}, Pay {E}{E}{E}{E}{E}: Return target artifact card from your graveyard to the battlefield
//! tapped.
// End of the generated card header.
// Provisional (unread dea7af7aabca, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::DrMadisonLi
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 1),
        ]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 3),
        ]))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 5),
        ]))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();
