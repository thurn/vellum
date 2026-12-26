// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Hall of Starnheim
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! {W}{W}{B}, {T}, Sacrifice this land and a creature you control: Create a 4/4 white Angel Warrior
//! creature token with flying and vigilance. Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Great Hall of Starnheim
static ANGEL_WARRIOR: CardDef = Token::AngelWarriorToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = Printed::GreatHallOfStarnheim
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(
            mana("{W}{W}{B}"),
            &[
                CostPart::TAP,
                CostPart::SACRIFICE,
                CostPart::sacrifice(creature_you_control()),
            ],
        ))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &ANGEL_WARRIOR, 1)),
    ])
    .card()
    .creating(&[&ANGEL_WARRIOR]);
