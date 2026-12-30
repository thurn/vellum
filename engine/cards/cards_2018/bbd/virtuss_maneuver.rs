// Generated from the card store by `just card header`: notes go below the end marker.
//! Virtus's Maneuver {2}{B}
//! Sorcery
//!
//! For each player, choose friend or foe. Each friend returns a creature card from their graveyard
//! to their hand. Each foe sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FRIENDS: Players = Players::WithNumber(NumberRank::Chose(0));
const FOES: Players = Players::WithNumber(NumberRank::Chose(1));

pub static CARD: CardDef = Printed::VirtussManeuver
    .abilities(&[Ability::spell().effect(&Effect::collect_options(
        each_player(),
        you(),
        &["friend", "foe"],
        &[
            sequence(&[
                for_each_player(
                    FRIENDS,
                    &choose(
                        Players::ThatPlayer,
                        cards_in(Zone::Graveyard, &Players::ThatPlayer, creature()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                ),
                return_to_hand(those()),
            ]),
            sacrifice_chosen(FOES, creature(), 1),
        ],
    ))])
    .card();
