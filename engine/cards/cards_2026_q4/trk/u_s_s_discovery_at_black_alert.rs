// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Discovery, at Black Alert {3}{G}{G}
//! Legendary Artifact — Spacecraft, 5/5
//!
//! Whenever U.S.S. Discovery enters or attacks, discover 5. (Exile cards from the top of your
//! library until you exile a nonland card with mana value 5 or less. Cast it without paying its
//! mana cost or put it into your hand. Put the rest on the bottom in a random order.)
//! Station
//! 6+ | Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(5));
const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);
pub static CARD: CardDef = Printed::USSDiscoveryAtBlackAlert
    .abilities(&[
        Ability::triggered(&ENTERS_OR_ATTACKS).effect(&DISCOVER),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<6>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .card();
