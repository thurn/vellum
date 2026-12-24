// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Man, Tony Stark {3}{R}{R}
//! Legendary Artifact Creature — Human Hero, 3/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Attacking creatures you control get +1/+0.
//! Whenever you cast a red spell, create a 2/1 colorless Robot Hero artifact creature token with
//! flying.
// End of the generated card header.
// Provisional (unread 5b8b0f8cc481, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Iron Man, Tony Stark
static ROBOT_HERO: CardDef = Token::RobotHeroToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::IronManTonyStark
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED)))
            .effect(&create_tokens(you(), &ROBOT_HERO, 1)),
    ])
    .card()
    .creating(&[&ROBOT_HERO]);
