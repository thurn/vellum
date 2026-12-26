// Generated from the card store by `just card header`: notes go below the end marker.
//! Culmination of Studies {X}{U}{R}
//! Sorcery
//!
//! Exile the top X cards of your library. For each land card exiled this way, create a Treasure
//! token. For each blue card exiled this way, draw a card. For each red card exiled this way,
//! Culmination of Studies deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const LANDS: Objects = matching(&Objects::ExiledThisWay, land());
const BLUE: Objects = matching(&Objects::ExiledThisWay, Filter::Colors(Colors::BLUE));
const RED: Objects = matching(&Objects::ExiledThisWay, Filter::Colors(Colors::RED));

pub static CARD: CardDef = Printed::CulminationOfStudies
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library_amount(&Players::You, &Amount::X)),
        create_tokens_arriving(you(), &TREASURE, Amount::Count(&LANDS), Arrival::NONE),
        Effect::Draw {
            player: you(),
            count: Amount::Count(&BLUE),
        },
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Count(&RED),
        },
    ]))])
    .card()
    .creating(&[&TREASURE]);
