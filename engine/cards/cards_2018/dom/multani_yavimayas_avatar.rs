// Generated from the card store by `just card header`: notes go below the end marker.
//! Multani, Yavimaya's Avatar {4}{G}{G}
//! Legendary Creature — Elemental Avatar, 0/0
//!
//! Reach, trample
//! Multani gets +1/+1 for each land you control and each land card in your graveyard.
//! {1}{G}, Return two lands you control to their owner's hand: Return this card from your graveyard
//! to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS_YOU_CONTROL: Objects = permanents(Filter::All(&[land(), yours()]));
const LAND_CARDS: Objects = cards_in(Zone::Graveyard, &Players::You, land());
const LANDS: Amount = Amount::Sum(
    &Amount::Count(&LANDS_YOU_CONTROL),
    &Amount::Count(&LAND_CARDS),
);

pub static CARD: CardDef = Printed::MultaniYavimayasAvatar
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(&LANDS, &LANDS, PtSigns::Plus)],
        }),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::Chosen(
                CostAction::ReturnToHand,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: land(),
                    other: false,
                    measure: Measure::Count(2),
                },
            )],
        ))
        .in_graveyard()
        .effect(&return_to_hand(this())),
    ])
    .card();
