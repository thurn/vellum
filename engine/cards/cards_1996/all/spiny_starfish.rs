// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiny Starfish {2}{U}
//! Creature — Starfish, 0/1
//!
//! {U}: Regenerate this creature.
//! At the beginning of each end step, if this creature regenerated this turn, create a 0/1 blue
//! Starfish creature token for each time it regenerated this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static STARFISH: CardDef = Token::StarfishToken.card();

const REGENERATIONS: Amount = Amount::TimesRegeneratedThisTurn(&Objects::This);

pub static CARD: CardDef = Printed::SpinyStarfish
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&regenerate(this())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                REGENERATIONS,
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&Effect::CreateTokens {
                player: you(),
                token: &STARFISH,
                count: REGENERATIONS,
                arrival: Arrival::NONE,
            }),
    ])
    .card()
    .creating(&[&STARFISH]);
