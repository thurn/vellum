// Generated from the card store by `just card header`: notes go below the end marker.
//! Toll of the Invasion {2}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it. That player discards that
//! card.
//! Amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't
//! control an Army, create a 0/0 black Zombie Army creature token first.)
// End of the generated card header.
// Provisional (unread cb2cd510a1b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TollOfTheInvasion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::Not(&Filter::Types(Types::LAND)),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
            amass(crate::tokens::ZOMBIES, 1),
        ]))])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
