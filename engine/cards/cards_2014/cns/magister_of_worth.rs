// Generated from the card store by `just card header`: notes go below the end marker.
//! Magister of Worth {4}{W}{B}
//! Creature — Angel, 4/4
//!
//! Flying
//! Will of the council — When this creature enters, starting with you, each player votes for grace
//! or condemnation. If grace gets more votes, each player returns each creature card from their
//! graveyard to the battlefield. If condemnation gets more votes or the vote is tied, destroy all
//! creatures other than this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const GRACE: Amount = Amount::Votes(0);
const CONDEMNATION: Amount = Amount::Votes(1);

pub static CARD: CardDef = Printed::MagisterOfWorth
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::vote(
        &["grace", "condemnation"],
        &if_else(
            Condition::Compare(GRACE, Comparison::MoreThan, CONDEMNATION),
            &Effect::OwnersPut(&return_to_battlefield(cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                creature(),
            ))),
            &destroy(Objects::Other(&permanents(creature()))),
        ),
    ))])
    .card();
