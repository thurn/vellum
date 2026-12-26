// Generated from the card store by `just card header`: notes go below the end marker.
//! Deceiver of Form {6}{C}
//! Creature — Eldrazi, 8/8
//!
//! ({C} represents colorless mana.)
//! At the beginning of combat on your turn, reveal the top card of your library. If a creature card
//! is revealed this way, you may have creatures you control other than this creature become copies
//! of that card until end of turn. You may put that card on the bottom of your library.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "That card", which is still the revealed one after creatures have become copies of it.
const REVEALED: Objects = Objects::RevealedBy(&Players::You);

pub static CARD: CardDef = Printed::DeceiverOfForm
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                reveal(top_of_library(&Players::You, 1)),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::CREATURE)),
                    &may(
                        you(),
                        &become_copy(
                            Objects::Other(&permanents(creature_you_control())),
                            those(),
                            Duration::EndOfTurn,
                        ),
                    ),
                ),
                may(you(), &put_into_library(REVEALED, LibraryPosition::Bottom)),
            ]),
        ),
    ])
    .card();
