// Generated from the card store by `just card header`: notes go below the end marker.
//! Alicia Masters, Skilled Sculptor {1}{R}
//! Legendary Creature — Human Artificer, 0/4
//!
//! At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a
//! Treasure token.
//! Sense the Good — At the beginning of your end step, each player gains control of all creatures
//! they own.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const ALL_CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::AliciaMastersSkilledSculptor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&for_each_object(
            ALL_CREATURES,
            &modify(
                Objects::Each,
                &[Modification::ControlBy(&Players::OwnerOf(Objects::Each))],
                Duration::Indefinite,
            ),
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Sense the Good")])
    .card()
    .creating(&[&TREASURE]);
