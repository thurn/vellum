// Generated from the card store by `just card header`: notes go below the end marker.
//! Gix's Command {3}{B}{B}
//! Sorcery
//!
//! Choose two —
//! • Put two +1/+1 counters on up to one creature. It gains lifelink until end of turn.
//! • Destroy each creature with power 2 or less.
//! • Return up to two creature cards from your graveyard to your hand.
//! • Each opponent sacrifices a creature with the greatest power among creatures they control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GixsCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &sequence(&[
                    may_choose(
                        you(),
                        permanents(creature()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    add_counters(those(), CounterKind::PlusOne, 2),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::LIFELINK)],
                        Duration::EndOfTurn,
                    ),
                ]),
                &[],
            ),
            Mode::new(
                &destroy(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    power_at_most(2),
                ]))),
                &[],
            ),
            Mode::new(
                &sequence(&[
                    may_choose(
                        you(),
                        cards_in(Zone::Graveyard, &Players::You, creature()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    return_to_hand(those()),
                    may_choose(
                        you(),
                        cards_in(Zone::Graveyard, &Players::You, creature()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    return_to_hand(those()),
                ]),
                &[],
            ),
            Mode::new(
                &sacrifice_chosen(
                    each_opponent(),
                    Filter::GreatestOfController(Stat::Power, Types::CREATURE),
                    1,
                ),
                &[],
            ),
        ],
    ))])
    .card();
