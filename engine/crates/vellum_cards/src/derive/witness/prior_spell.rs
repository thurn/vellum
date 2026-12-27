//! A spell of a color cast before the card, for "you've cast another blue spell this turn"
//! ([`Condition::CastAnother`]).

use vellum_card::words::Words;
use vellum_card::{CardDef, Colors, Condition, Filter, Node};
use vellum_scenario::{Action, Permanent};
use vellum_scenario_types::{ME, Resolve};

use super::{DAMAGED_OPPONENT, Witness};
use crate::names;

/// A spell with no target and no choice, and the lands that pay for it. What it draws is a land.
const fn cast(
    words: &'static str,
    hand: &'static [&'static str],
    mine: &'static [Permanent],
    prelude: &'static [Action],
) -> Witness {
    Witness {
        words,
        mine,
        theirs: &[],
        hand,
        theirs_graveyard: &[],
        mine_graveyard: &[],
        mine_library: &[names::PLAINS, names::PLAINS],
        prelude,
    }
}

static WHITE: Witness = cast(
    "after a white spell",
    &[names::REVITALIZE],
    &[Permanent::new(names::PLAINS), Permanent::new(names::PLAINS)],
    &[ME.casts(names::REVITALIZE), Resolve],
);
static BLUE: Witness = cast(
    "after a blue spell",
    &[names::REACH_THROUGH_MISTS],
    &[Permanent::new(names::ISLAND)],
    &[ME.casts(names::REACH_THROUGH_MISTS), Resolve],
);
static BLACK: Witness = cast(
    "after a black spell",
    &[names::NIGHTS_WHISPER],
    &[Permanent::new(names::SWAMP), Permanent::new(names::SWAMP)],
    &[ME.casts(names::NIGHTS_WHISPER), Resolve],
);
static GREEN: Witness = cast(
    "after a green spell",
    &[names::FOG],
    &[Permanent::new(names::FOREST)],
    &[ME.casts(names::FOG), Resolve],
);

/// One witness for each condition of `def` that asks for another spell: a spell of the color it
/// names, or a red one if it names none. A card asked about the color it does not have needs one of
/// another color too, which the witnesses of the card's other entries supply.
pub(super) fn witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let mut found: Vec<&'static Witness> = Vec::new();
    def.walk(&mut |node| {
        let Node::Condition(&Condition::CastAnother(filter)) = node else {
            return;
        };
        let mut named = Colors::NONE;
        filter.walk(&mut |node| {
            if let Node::Filter(Filter::ColorWords(word)) = node {
                named = named.union(word.read(&Words::NONE));
            }
        });
        let witness = [
            (Colors::WHITE, &WHITE),
            (Colors::BLUE, &BLUE),
            (Colors::BLACK, &BLACK),
            (Colors::GREEN, &GREEN),
        ]
        .into_iter()
        .find(|(color, _)| named.intersects(*color))
        .map_or(&DAMAGED_OPPONENT, |(_, witness)| witness);
        if !found.iter().any(|&w| std::ptr::eq(w, witness)) {
            found.push(witness);
        }
    });
    found
}
