// Generated from the card store by `just card header`: notes go below the end marker.
//! Regna's Sanction {3}{W}
//! Sorcery
//!
//! For each player, choose friend or foe. Each friend puts a +1/+1 counter on each creature they
//! control. Each foe chooses one untapped creature they control, then taps the rest.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FRIENDS: Players = Players::WithNumber(NumberRank::Chose(0));
const FOES: Players = Players::WithNumber(NumberRank::Chose(1));

pub static CARD: CardDef = Printed::RegnasSanction
    .abilities(&[Ability::spell().effect(&Effect::collect_options(
        each_player(),
        you(),
        &["friend", "foe"],
        &[
            add_counters(
                cards_in(Zone::Battlefield, &FRIENDS, creature()),
                CounterKind::PlusOne,
                1,
            ),
            sequence(&[
                Effect::Choice(ChoiceEffect::EachChoosesOwn {
                    players: FOES,
                    among: Filter::All(&[creature(), Filter::Not(&Filter::Tapped)]),
                }),
                Effect::Tap(except_those(&cards_in(
                    Zone::Battlefield,
                    &FOES,
                    creature(),
                ))),
            ]),
        ],
    ))])
    .card();
