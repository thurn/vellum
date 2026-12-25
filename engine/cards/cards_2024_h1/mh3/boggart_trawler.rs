// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Trawler {2}{B}
//! Creature — Goblin, 3/1
//!
//! When this creature enters, exile target player's graveyard.
//!
//! Boggart Bog
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BoggartTrawler,
    PrintedShape::BoggartTrawler,
    &[
        Printed::BoggartTrawler.abilities(&[Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&exile(graveyard_of(&target_player())))]),
        Printed::BoggartBog.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        ]),
    ],
);
