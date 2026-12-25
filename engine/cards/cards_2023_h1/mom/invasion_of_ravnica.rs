// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Ravnica {5}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, exile target nonland permanent an opponent controls that isn't exactly
//! two colors.
//!
//! Guildpact Paragon
//! Artifact Creature — Construct, 5/5
//!
//! Whenever you cast a spell that's exactly two colors, look at the top six cards of your library.
//! You may reveal a card that's exactly two colors from among them and put it into your hand. Put
//! the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfRavnica,
    PrintedShape::InvasionOfRavnica,
    &[
        Printed::InvasionOfRavnica.abilities(&[
            Ability::siege(),
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::permanent(Filter::All(&[
                    nonland(),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Not(&two_colors()),
                ])))
                .effect(&exile(target())),
        ]),
        Printed::GuildpactParagon.abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            two_colors(),
        ))
        .effect(&dig(
            you(),
            6,
            Taken::Choose(&may_reveal_into_hand(two_colors())),
            LibraryOrder::Random,
        ))]),
    ],
);
