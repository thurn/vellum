// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Vinecrasher {3}{G}
//! Creature — Plant Centaur, 1/1
//!
//! Trample
//! This creature enters with a number of +1/+1 counters on it equal to the number of land cards in
//! all graveyards.
//! Whenever a land card is put into a graveyard from anywhere, you may pay {G}{G}. If you do,
//! return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::CentaurVinecrasher
        .keywords(Keywords::TRAMPLE)
        .abilities(&[
            Ability::replacing(&Replacement::enters_with_counters(
                CounterKind::PlusOne,
                &Amount::Count(&cards_in(Zone::Graveyard, &Players::EachPlayer, land())),
            )),
            Ability::triggered(
                &const {
                    Trigger::put_into_graveyard_from(ZoneSet::ALL, vellum_card::Subject::A(land()))
                },
            )
            .in_graveyard()
            .effect(&sequence(&[
                may_pay(you(), mana("{G}{G}")),
                if_then(Condition::Did, &return_to_hand(this())),
            ])),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
