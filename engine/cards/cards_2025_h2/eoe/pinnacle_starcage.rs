// Generated from the card store by `just card header`: notes go below the end marker.
//! Pinnacle Starcage {1}{W}{W}
//! Artifact
//!
//! When this artifact enters, exile all artifacts and creatures with mana value 2 or less until
//! this artifact leaves the battlefield.
//! {6}{W}{W}: Put each card exiled with this artifact into its owner's graveyard, then create a 2/2
//! colorless Robot artifact creature token for each card put into a graveyard this way. Sacrifice
//! this artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ROBOT: CardDef = Token::RobotTokenC22.card();

/// The exiled cards that reached a graveyard, and none that a replacement effect sent elsewhere.
const PUT_INTO_GRAVEYARD: Objects = matching(&Objects::Those, Filter::InZone(Zone::Graveyard));

pub static CARD: CardDef = Printed::PinnacleStarcage
    .abilities(&[
        when_enters(&exile_until_this_leaves(permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
            mana_value_at_most(2),
        ])))),
        Ability::activated(Cost::mana(mana("{6}{W}{W}"))).effect(&sequence(&[
            put_into_graveyard(exiled_with_this()),
            create_tokens_arriving(
                you(),
                &ROBOT,
                Amount::Count(&PUT_INTO_GRAVEYARD),
                Arrival::NONE,
            ),
            sacrifice(this()),
        ])),
    ])
    .card()
    .creating(&[&ROBOT]);
