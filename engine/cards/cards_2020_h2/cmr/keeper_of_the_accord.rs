// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of the Accord {3}{W}
//! Creature — Human Soldier, 3/4
//!
//! At the beginning of each opponent's end step, if that player controls more creatures than you,
//! create a 1/1 white Soldier creature token.
//! At the beginning of each opponent's end step, if that player controls more lands than you, you
//! may search your library for a basic Plains card, put it onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierToken.card();

const OPPONENTS_END_STEP: Trigger = Trigger::step(TurnStep::End, Players::EachOpponent);

const YOUR_CREATURES: Amount = Amount::Count(&permanents(creature_you_control()));

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    land(),
    Filter::Whose(&Players::You),
])));

const THEY_HAVE_MORE_CREATURES: Condition = Condition::Compare(
    Amount::Most(Players::ThatPlayer, &YOUR_CREATURES),
    Comparison::MoreThan,
    YOUR_CREATURES,
);

const THEY_HAVE_MORE_LANDS: Condition = Condition::Compare(
    Amount::Most(Players::ThatPlayer, &YOUR_LANDS),
    Comparison::MoreThan,
    YOUR_LANDS,
);

pub static CARD: CardDef = Printed::KeeperOfTheAccord
    .abilities(&[
        Ability::triggered(&OPPONENTS_END_STEP)
            .only_if(&THEY_HAVE_MORE_CREATURES)
            .effect(&create_tokens(you(), &SOLDIER, 1)),
        Ability::triggered(&OPPONENTS_END_STEP)
            .only_if(&THEY_HAVE_MORE_LANDS)
            .effect(&may(
                you(),
                &Effect::Search {
                    player: Players::You,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Plains),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    count: Amount::Fixed(1),
                    found: Found::OntoBattlefieldTapped,
                },
            )),
    ])
    .card()
    .creating(&[&SOLDIER]);
