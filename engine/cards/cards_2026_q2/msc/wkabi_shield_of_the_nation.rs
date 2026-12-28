// Generated from the card store by `just card header`: notes go below the end marker.
//! W'Kabi, Shield of the Nation {1}{G}
//! Legendary Creature — Human Warrior Hero, 2/3
//!
//! Vigilance
//! Whenever you attack with your commander, if you control an artifact with mana value 4 or
//! greater, create a 4/4 green Rhino creature token with trample.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: W'Kabi, Shield of the Nation
const TRIGGER_0: Trigger = Trigger::attack_with(
    Players::You,
    Filter::All(&[Filter::Owned(&Players::You), Filter::Commander]),
    Declared::at_least(1),
);
static RHINO: CardDef = Token::RhinoToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::WkabiShieldOfTheNation
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    mana_value_at_least(4),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&create_tokens(you(), &RHINO, 1))])
    .card()
    .creating(&[&RHINO]);
