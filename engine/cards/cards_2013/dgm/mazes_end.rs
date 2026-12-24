// Generated from the card store by `just card header`: notes go below the end marker.
//! Maze's End
//! Land
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! {3}, {T}, Return this land to its owner's hand: Search your library for a Gate card, put it onto
//! the battlefield, then shuffle. If you control ten or more Gates with different names, you win
//! the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GATES: Objects = permanents(Filter::All(&[Filter::Subtype(Subtype::Gate), yours()]));

pub static CARD: CardDef = Printed::MazesEnd
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::TAP, CostPart::RETURN_THIS],
        ))
        .effect(&sequence(&[
            search(
                you(),
                Filter::Subtype(Subtype::Gate),
                Found::OntoBattlefield,
            ),
            if_then(
                Condition::Compare(
                    Amount::Distinct(Quality::Name, &GATES),
                    Comparison::AtLeast,
                    Amount::Fixed(10),
                ),
                &win_game(you()),
            ),
        ])),
    ])
    .card();
