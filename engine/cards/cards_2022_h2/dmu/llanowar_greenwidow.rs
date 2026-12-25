// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Greenwidow {2}{G}
//! Creature — Spider, 4/3
//!
//! Reach, trample
//! Domain — {7}{G}: Return this card from your graveyard to the battlefield tapped. It gains "If
//! this permanent would leave the battlefield, exile it instead of putting it anywhere else." This
//! ability costs {1} less to activate for each basic land type among lands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

const DOMAIN: Amount = Amount::Distinct(
    Quality::BasicLandType,
    &permanents(Filter::All(&[land(), yours()])),
);

pub static CARD: CardDef = Printed::LlanowarGreenwidow
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::activated(Cost::mana(mana("{7}{G}")))
        .in_graveyard()
        .costs_less_by(&DOMAIN)
        .domain()
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                attacking_if: None,
                counters_if: None,
                counters: &[],
                changed: &[],
            }),
            exile_instead_if_it_leaves(those()),
        ]))])
    .card();
