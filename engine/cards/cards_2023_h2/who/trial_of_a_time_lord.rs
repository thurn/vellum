// Generated from the card store by `just card header`: notes go below the end marker.
//! Trial of a Time Lord {1}{W}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III — Exile target nontoken creature an opponent controls until this Saga leaves the
//! battlefield.
//! IV — Starting with you, each player votes for innocent or guilty. If guilty gets more votes, the
//! owner of each card exiled with this Saga puts that card on the bottom of their library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const INNOCENT: Amount = Amount::Votes(0);
const GUILTY: Amount = Amount::Votes(1);

pub static CARD: CardDef = Printed::TrialOfATimeLord
    .abilities(&[
        Ability::chapters::<1, 3>()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    creature(),
                    nontoken(),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::chapter(4).effect(&Effect::vote(
            &["innocent", "guilty"],
            &if_then(
                Condition::Compare(GUILTY, Comparison::MoreThan, INNOCENT),
                &put_into_library(exiled_with_this(), LibraryPosition::BottomAnyOrder),
            ),
        )),
    ])
    .card();
