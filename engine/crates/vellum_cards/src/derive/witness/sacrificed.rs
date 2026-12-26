//! Witnesses for the permanents of a kind that a player sacrificed earlier in the turn
//! ([`Tally::SacrificedMatching`]): "if you sacrificed three or more Clues this turn". Arcbound
//! Ravager's cost of "Sacrifice an artifact" takes them, at no other price: three Clues, or two and
//! an artifact that is none. A creature card is in hand, for an effect that puts one onto the
//! battlefield.

use vellum_card::{Amount, CardDef, CounterKind, Filter, Node, Subtype, Tally};
use vellum_scenario::{Action, Permanent};
use vellum_scenario_types::{ME, Resolve};

use super::Witness;
use crate::{names, props};

const RAVAGER: &str = names::ARCBOUND_RAVAGER;

const fn after(
    words: &'static str,
    mine: &'static [Permanent],
    prelude: &'static [Action],
) -> Witness {
    Witness {
        words,
        mine,
        theirs: &[],
        hand: &[names::GRIZZLY_BEARS],
        theirs_graveyard: &[],
        mine_graveyard: &[],
        mine_library: &[],
        prelude,
    }
}

static CLUES: [Witness; 2] = [
    after(
        "after you sacrificed three Clues",
        &[
            Permanent::new(RAVAGER).counters(CounterKind::PlusOne, 1),
            Permanent::new(names::WRENCH),
            Permanent::new(names::KNIFE),
            Permanent::new(names::LEAD_PIPE),
        ],
        &[
            ME.activates(RAVAGER, 0),
            ME.picks(names::WRENCH),
            Resolve,
            ME.activates(RAVAGER, 0),
            ME.picks(names::KNIFE),
            Resolve,
            ME.activates(RAVAGER, 0),
            ME.picks(names::LEAD_PIPE),
            Resolve,
        ],
    ),
    after(
        "after you sacrificed two Clues and another artifact",
        &[
            Permanent::new(RAVAGER).counters(CounterKind::PlusOne, 1),
            Permanent::new(names::WRENCH),
            Permanent::new(names::KNIFE),
            Permanent::new(props::ARTIFACT.card),
        ],
        &[
            ME.activates(RAVAGER, 0),
            ME.picks(names::WRENCH),
            Resolve,
            ME.activates(RAVAGER, 0),
            ME.picks(names::KNIFE),
            Resolve,
            ME.activates(RAVAGER, 0),
            ME.picks(props::ARTIFACT.card),
            Resolve,
        ],
    ),
];

/// The witnesses, if `def` counts the Clues a player sacrificed.
pub(super) fn sacrifice_witnesses(def: &CardDef) -> &'static [Witness] {
    let mut asks = false;
    def.walk(&mut |node| {
        if let Node::Amount(Amount::Tally(_, Tally::SacrificedMatching(filter), _)) = node {
            asks |= **filter == Filter::Subtype(Subtype::Clue);
        }
    });
    if asks { &CLUES } else { &[] }
}
