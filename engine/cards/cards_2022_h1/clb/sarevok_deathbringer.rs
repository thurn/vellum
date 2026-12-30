// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarevok, Deathbringer {3}{B}
//! Legendary Creature — Human Knight, 3/4
//!
//! At the beginning of each player's end step, if no permanents left the battlefield this turn,
//! that player loses X life, where X is Sarevok's power.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarevokDeathbringer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::LessThan,
                Amount::Fixed(1),
            ))
            .effect(&Effect::LoseLife {
                player: that_player(),
                amount: Amount::Power(Objects::This),
            })
            .where_x(),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
