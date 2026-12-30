// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonshae Pixie {3}{U}
//! Creature — Faerie, 2/2
//!
//! Flying
//! When this creature enters, draw cards equal to the number of opponents who were dealt combat
//! damage this turn.
//!
//! Pixie Dust {1}{U}
//! Instant — Adventure
//!
//! Up to three target creatures gain flying until end of turn. (Then exile this card. You may cast
//! the creature later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of opponents who were dealt combat damage this turn", counting opponents who have
/// left the game since.
const OPPONENTS_HIT: Amount = Amount::PlayersWho(
    Players::EachOpponent,
    &Condition::Compare(
        Amount::Tally(Players::You, Tally::CombatDamageTaken, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
);

pub static CARD: CardDef = card_with_shape(
    Card::MoonshaePixie,
    PrintedShape::MoonshaePixie,
    &[
        Printed::MoonshaePixie
            .keywords(Keywords::FLYING)
            .abilities(&[when_enters(&Effect::Draw {
                player: you(),
                count: OPPONENTS_HIT,
            })]),
        Printed::PixieDust.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ))]),
    ],
);
