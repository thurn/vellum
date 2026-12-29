// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontline Heroism {2}{R}
//! Enchantment
//!
//! When this enchantment enters, create a 1/1 red Soldier creature token with haste.
//! Whenever you cast a spell that targets only a single creature you control, create a 1/1 red
//! Soldier creature token with haste, then copy that spell. The copy targets that token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Frontline Heroism
static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::FrontlineHeroism
    .abilities(&[
        when_enters(&create_tokens(you(), &SOLDIER, 1)),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                only: true,
            },
        ))
        .effect(&sequence(&[
            create_tokens(you(), &SOLDIER, 1),
            Effect::OnStack(StackEffect::CopyTargeting {
                of: Objects::TriggeredOn,
                to: Objects::Those,
            }),
        ])),
    ])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
