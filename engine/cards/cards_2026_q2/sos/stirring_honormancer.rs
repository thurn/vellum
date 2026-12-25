// Generated from the card store by `just card header`: notes go below the end marker.
//! Stirring Honormancer {2}{W}{W/B}{B}
//! Creature — Rhino Bard, 4/5
//!
//! When this creature enters, look at the top X cards of your library, where X is the number of
//! creatures you control. Put one of those cards into your hand and the rest into your graveyard.
// End of the generated card header.
// Provisional (unread 76d58e73c61f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StirringHonormancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&dig_looking(
            you(),
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            Taken::Choose(&Choose {
                count: 1,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            LibraryRest::Graveyard,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
