// Generated from the card store by `just card header`: notes go below the end marker.
//! Voice of Resurgence {G}{W}
//! Creature — Elemental, 2/2
//!
//! Whenever an opponent casts a spell during your turn and when this creature dies, create a green
//! and white Elemental creature token with "This token's power and toughness are each equal to the
//! number of creatures you control."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Voice of Resurgence

static ELEMENTAL: CardDef = Token::ElementalTokenWg
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&YOUR_CREATURES, &YOUR_CREATURES)],
    })])
    .card();
static YOUR_CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));
static MAKE: Effect = create_tokens(you(), &ELEMENTAL, 1);

pub static CARD: CardDef = Printed::VoiceOfResurgence
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .triggers_while(&Condition::TurnOf(Players::You))
            .effect(&MAKE),
        Ability::triggered(&Trigger::DIES)
            .effect(&MAKE)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
