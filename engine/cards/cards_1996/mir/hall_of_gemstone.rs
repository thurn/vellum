// Generated from the card store by `just card header`: notes go below the end marker.
//! Hall of Gemstone {1}{G}{G}
//! World Enchantment
//!
//! At the beginning of each player's upkeep, that player chooses a color. Until end of turn, lands
//! tapped for mana produce mana of the chosen color instead of any other color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOSEN_COLOR: ManaChange = ManaChange::ChosenColorInstead {
    tapped: Filter::Types(Types::LAND),
};

pub static CARD: CardDef = Printed::HallOfGemstone
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                choose_value(that_player(), ChosenKind::Color),
                change_mana(&CHOSEN_COLOR, Duration::EndOfTurn),
            ]),
        ),
    ])
    .card();
