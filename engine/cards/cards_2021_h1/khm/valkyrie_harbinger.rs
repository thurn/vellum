// Generated from the card store by `just card header`: notes go below the end marker.
//! Valkyrie Harbinger {4}{W}{W}
//! Creature — Angel Cleric, 4/5
//!
//! Flying
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! At the beginning of each end step, if you gained 4 or more life this turn, create a 4/4 white
//! Angel creature token with flying and vigilance.
// End of the generated card header.
// Phase draft e28ac18c0629: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Valkyrie Harbinger
static ANGEL: CardDef = Token::AngelToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = Printed::ValkyrieHarbinger
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&create_tokens(you(), &ANGEL, 1)),
    ])
    .card()
    .creating(&[&ANGEL]);
