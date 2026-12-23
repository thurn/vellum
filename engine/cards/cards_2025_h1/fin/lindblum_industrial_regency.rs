// Generated from the card store by `just card header`: notes go below the end marker.
//! Lindblum, Industrial Regency
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {R}.
//!
//! Mage Siege {2}{R}
//! Instant — Adventure
//!
//! Create a 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token
//! deals 1 damage to each opponent."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WIZARD: CardDef = Token::WizardToken
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .effect(&deal_damage_to(each_opponent(), 1)),
    ])
    .card();

pub static CARD: CardDef = card_with_shape(
    Card::LindblumIndustrialRegency,
    PrintedShape::LindblumIndustrialRegency,
    &[
        Printed::LindblumIndustrialRegency.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        ]),
        Printed::MageSiege.abilities(&[Ability::spell().effect(&create_tokens(you(), &WIZARD, 1))]),
    ],
)
.creating(&[&WIZARD]);
