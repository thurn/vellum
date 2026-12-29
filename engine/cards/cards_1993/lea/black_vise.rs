// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Vise {1}
//! Artifact
//!
//! As this artifact enters, choose an opponent.
//! At the beginning of the chosen player's upkeep, this artifact deals X damage to that player,
//! where X is the number of cards in their hand minus 4.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackVise
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Chosen))
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(that_player()),
                amount: Amount::Difference(
                    &Amount::Count(&cards_in(Zone::Hand, &Players::ThatPlayer, Filter::Any)),
                    &Amount::Fixed(4),
                ),
            }),
    ])
    .card();
