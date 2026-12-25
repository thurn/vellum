// Generated from the card store by `just card header`: notes go below the end marker.
//! Down, Down to Goblin-town {2}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Target opponent reveals their hand. You choose a nonland card from it. That player discards
//! that card.
//! II — Amass Goblins 1. (Put a +1/+1 counter on an Army you control. It's also a Goblin. If you
//! don't control an Army, create a 0/0 black Goblin Army creature token first.)
//! III, IV — Target opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread ba26bf1dbf00, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DownDownToGoblinTown
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
        Ability::chapter(2).effect(&amass(crate::tokens::GOBLINS, 1)),
        Ability::chapters::<3, 4>()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                gain_life(you(), 1),
            ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card()
    .creating(&[&crate::tokens::GOBLIN_ARMY]);
