// Generated from the card store by `just card header`: notes go below the end marker.
//! Krav, the Unredeemed {4}{B}
//! Legendary Creature — Demon, 3/3
//!
//! Partner with Regna, the Redeemer (When this creature enters, target player may put Regna into
//! their hand from their library, then shuffle.)
//! {B}, Sacrifice X creatures: Target player draws X cards and gains X life. Put X +1/+1 counters
//! on Krav.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE_X: Cost = Cost::of(mana("{B}"), &[CostPart::sacrifice_x(creature())]);

pub static CARD: CardDef = Printed::KravTheUnredeemed
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Regna, the Redeemer")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Regna, the Redeemer"),
        )),
        Ability::activated(SACRIFICE_X)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::Draw {
                    player: target_player(),
                    count: Amount::X,
                },
                Effect::GainLife {
                    player: target_player(),
                    amount: Amount::X,
                },
                Effect::AddCounters {
                    objects: this(),
                    kind: CounterKind::PlusOne,
                    count: Amount::X,
                },
            ])),
    ])
    .card();
