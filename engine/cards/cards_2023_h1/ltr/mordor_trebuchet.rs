// Generated from the card store by `just card header`: notes go below the end marker.
//! Mordor Trebuchet {2}{B}
//! Artifact Creature — Wall, 1/4
//!
//! Defender
//! Whenever you attack with one or more Goblins and/or Orcs, create a 2/1 colorless Construct
//! artifact creature token with flying named Ballistic Boulder that's tapped and attacking.
//! Sacrifice that token at end of combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mordor Trebuchet
const TRIGGER_0: Trigger = Trigger::attack_with(
    Players::You,
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Goblin),
        Filter::Subtype(Subtype::Orc),
    ]),
    Declared::at_least(1),
);
static BALLISTIC_BOULDER: CardDef = Token::BallisticBoulder.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MordorTrebuchet
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            create_attacking_tokens(you(), &BALLISTIC_BOULDER, 1, each_opponent()),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Token))])])
    .card()
    .creating(&[&BALLISTIC_BOULDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
