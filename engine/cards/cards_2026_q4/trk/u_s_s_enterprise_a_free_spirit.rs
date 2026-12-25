// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Enterprise-A, Free Spirit {3}{W}{W}
//! Legendary Artifact — Spacecraft, 5/5
//!
//! Ward {2}
//! When U.S.S. Enterprise-A enters, create three 1/1 red Officer creature tokens.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
//! 6+ | Flying, lifelink
// End of the generated card header.
// Provisional (unread c6cb88f08f27, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: U.S.S. Enterprise-A, Free Spirit
static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef = Printed::USSEnterpriseAFreeSpirit
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        when_enters(&create_tokens(you(), &OFFICER, 3)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<6>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::LIFELINK)),
        ])),
    ])
    .card()
    .creating(&[&OFFICER]);
