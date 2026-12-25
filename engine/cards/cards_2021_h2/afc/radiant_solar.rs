// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Solar {5}{W}
//! Creature — Angel, 3/6
//!
//! Flying, lifelink
//! Whenever this creature or another nontoken creature you control enters, venture into the
//! dungeon. (Enter the first room or advance to the next room.)
//! {W}, Discard this card: Venture into the dungeon and you gain 3 life.
// End of the generated card header.
// Provisional (unread 1f67110a4931, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RadiantSolar
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&venture(you())),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::DISCARD]))
            .in_hand()
            .effect(&sequence(&[venture(you()), gain_life(you(), 3)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
