// Generated from the card store by `just card header`: notes go below the end marker.
//! Check for Traps {1}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it. Exile that card. If an
//! instant card or a card with flash is exiled this way, they lose 1 life. Otherwise, you lose 1
//! life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILED_QUICK: Objects = Objects::Matching(
    &Objects::ExiledThisWay,
    Filter::AnyOf(&[
        Filter::Types(Types::INSTANT),
        Filter::Keywords(Keywords::FLASH),
    ]),
);

pub static CARD: CardDef = Printed::CheckForTraps
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            if_else(
                exists(&EXILED_QUICK),
                &lose_life(target_player(), 1),
                &lose_life(you(), 1),
            ),
        ]))])
    .card();
