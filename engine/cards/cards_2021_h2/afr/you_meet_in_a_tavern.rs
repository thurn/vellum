// Generated from the card store by `just card header`: notes go below the end marker.
//! You Meet in a Tavern {2}{G}{G}
//! Sorcery
//!
//! Choose one —
//! • Form a Party — Look at the top five cards of your library. You may reveal any number of
//! creature cards from among them and put them into your hand. Put the rest on the bottom of your
//! library in a random order.
//! • Start a Brawl — Creatures you control get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may reveal any number of creature cards from among them and put them into your hand."
static CREATURES: Choose = Choose {
    count: 5,
    up_to: true,
    filter: Filter::Types(Types::CREATURE),
    to: PutTo::Hand { reveal: true },
    different: None,
};

pub static CARD: CardDef = Printed::YouMeetInATavern
    .abilities(&[Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &dig(you(), 5, Taken::Choose(&CREATURES), LibraryOrder::Random),
                &[],
            )
            .costed(ManaCost::NONE, Some("Form a Party")),
            Mode::new(
                &modify(
                    permanents(creature_you_control()),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
                &[],
            )
            .costed(ManaCost::NONE, Some("Start a Brawl")),
    ]))])
    .card();
