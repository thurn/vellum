// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Titan {3}{G}{G}
//! Enchantment Creature — Saga Giant, 7/7
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Mill five cards.
//! II — Return all land cards from your graveyard to the battlefield tapped.
//! III — Until end of turn, another target creature you control gains trample and gets +X/+X, where
//! X is the number of lands you control.
//! Reach, trample
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of lands you control."
static LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::SummonTitan
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::chapter(1).effect(&mill(you(), 5)),
        Ability::chapter(2).effect(&put_onto_battlefield(&PutOnto {
            objects: cards_in(Zone::Graveyard, &Players::You, land()),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            attacking_if: None,
            counters_if: None,
            counters: &[],
            changed: &[],
        })),
        Ability::chapter(3)
            .target(&TargetSpec::permanent(creature_you_control()).other())
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::plus_pt_by(&LANDS, &LANDS),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
