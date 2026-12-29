// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferrafor, Young Yew {6}{G}
//! Legendary Creature — Treefolk Druid, 4/7
//!
//! When Ferrafor enters, create a number of 1/1 green Saproling creature tokens equal to the number
//! of counters among creatures target player controls.
//! {T}: Double the number of each kind of counter on target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::FerraforYoungYew
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&Effect::CreateTokens {
                player: you(),
                token: &SAPROLING,
                count: Amount::AllCounters(&Objects::InZoneOf {
                    zone: Zone::Battlefield,
                    players: &Players::Target(SpecIx::new(0)),
                    filter: creature(),
                }),
                arrival: Arrival::NONE,
            }),
        Ability::activated(Cost::part(&CostPart::TAP))
            .target(&TargetSpec::creature())
            .effect(&double_each_kind_of_counter(target())),
    ])
    .card()
    .creating(&[&SAPROLING]);
