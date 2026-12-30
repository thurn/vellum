// Generated from the card store by `just card header`: notes go below the end marker.
//! Jenson Carthalion, Druid Exile {G}{W}
//! Legendary Creature — Human Druid, 2/2
//!
//! Whenever you cast a multicolored spell, scry 1. If that spell was all colors, create a 4/4 white
//! Angel creature token with flying and vigilance.
//! {5}, {T}: Add {W}{U}{B}{R}{G}.
// End of the generated card header.

use crate::prelude::*;

// Token printings as made by: Jenson Carthalion, Druid Exile
static ANGEL: CardDef = Token::AngelTokenW44
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = Printed::JensonCarthalionDruidExile
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored)).effect(&sequence(&[
            scry(you(), 1),
            if_then(
                Condition::Is(Objects::TriggeredOn, Filter::ColorCount(5)),
                &create_tokens(you(), &ANGEL, 1),
            ),
        ])),
        Ability::mana_of(
            Cost::of(mana("{5}"), &[CostPart::TAP]),
            &[
                Term::one(ManaColor::White),
                Term::one(ManaColor::Blue),
                Term::one(ManaColor::Black),
                Term::one(ManaColor::Red),
                Term::one(ManaColor::Green),
            ],
        ),
    ])
    .card()
    .creating(&[&ANGEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
