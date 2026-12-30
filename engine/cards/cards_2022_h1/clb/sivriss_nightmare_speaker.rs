// Generated from the card store by `just card header`: notes go below the end marker.
//! Sivriss, Nightmare Speaker {3}{B}
//! Legendary Creature — Snake Cleric Warlock, 3/3
//!
//! {T}, Sacrifice another creature or an artifact: For each opponent, you mill a card, then return
//! that card from your graveyard to your hand unless that player pays 3 life. (To mill a card, put
//! the top card of your library into your graveyard.)
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Another creature or an artifact": only the creature must be another, so Sivriss can be sacrificed
/// to its own ability while it is an artifact.
const SACRIFICED: Filter = Filter::AnyOf(&[
    Filter::All(&[creature(), Filter::ANOTHER]),
    Filter::Types(Types::ARTIFACT),
]);

pub static CARD: CardDef = Printed::SivrissNightmareSpeaker
    .abilities(&[
        Ability::activated(Cost::of(
            ManaCost::NONE,
            &[CostPart::TAP, CostPart::sacrifice(SACRIFICED)],
        ))
        .effect(&for_each_player(
            each_opponent(),
            &sequence(&[
                mill(you(), 1),
                unless(
                    &return_to_hand(Objects::Matching(
                        &Objects::Milled,
                        Filter::InZone(Zone::Graveyard),
                    )),
                    that_player(),
                    Cost::part(&CostPart::Life(3)),
                ),
            ]),
        )),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
