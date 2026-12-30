// Generated from the card store by `just card header`: notes go below the end marker.
//! Kadena's Silencer {1}{U}
//! Creature — Snake Wizard, 2/1
//!
//! When this creature is turned face up, counter all abilities your opponents control.
//! Megamorph {1}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KadenasSilencer
    .abilities(&[
        Ability::triggered(&Trigger::of(TriggerEvent::TurnedFaceUp, vellum_card::Subject::This)).effect(
            &Effect::OnStack(StackEffect::CounterAbilities(Players::EachOpponent)),
        ),
    ])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{1}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
