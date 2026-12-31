//! Generated scenarios of a card that rolls a die ([`Effect::RollDie`]): each starting
//! position is played once for each end of each row of the results table, with the roll fixed
//! there ([`Scenario::rolls`]), so that each row runs and a row that started or ended one
//! result away would show.

use std::cell::RefCell;

use vellum_card::{Behavior, CardDef, ChoiceEffect, Condition, Effect, TriggerEvent};
use vellum_scenario::Scenario;

/// The most die rolls one scenario fixes: more than any generated scenario makes.
const ROLLS: usize = 8;

/// `positions`, each once for each result to fix the card's die rolls at, or once with no
/// result fixed when the card rolls no die.
pub(super) fn with_rolls<P: Copy, W: Copy>(
    def: &CardDef,
    positions: Vec<(P, W)>,
) -> Vec<(P, W, Option<u8>)> {
    let results = results(def);
    positions
        .into_iter()
        .flat_map(|(place, witness)| {
            let rolled: Vec<Option<u8>> = if results.is_empty() {
                vec![None]
            } else {
                results.iter().copied().map(Some).collect()
            };
            rolled.into_iter().map(move |r| (place, witness, r))
        })
        .collect()
}

/// `start` with its die rolls all coming up `result`, if one is given.
pub(super) fn rolling(start: &Scenario, result: Option<u8>) -> Scenario {
    match result {
        Some(result) => start.rolls(Vec::leak(vec![result; ROLLS])),
        None => *start,
    }
}

/// The ends of the rows of every results table on the card, in order, each once; a row
/// with no upper end ends at the die's last face. A card that asks what a die came up as has
/// the number it asks for and the one below, and one that asks for a die's highest face has that
/// face of the dice the card rolls and the one below.
fn results(def: &CardDef) -> Vec<u8> {
    let results = RefCell::new(Vec::new());
    let add = |end: u8| {
        let mut results = results.borrow_mut();
        if !results.contains(&end) {
            results.push(end);
        }
    };
    let highest_face = (def.faces.iter().flat_map(|face| face.abilities))
        .any(|a| a.trigger().map(|t| t.event) == Some(TriggerEvent::NaturalMaximum));
    for ability in def.faces.iter().flat_map(|face| face.abilities) {
        match ability.trigger().map(|t| t.event) {
            Some(
                TriggerEvent::RolledNatural(n)
                | TriggerEvent::RolledAtLeast(n)
                | TriggerEvent::RolledValue(n),
            ) => {
                add(n - 1);
                add(n);
            }
            // Each end of the range, and the result past it.
            Some(TriggerEvent::RolledDieInRange { min, max }) => {
                for end in [min, max, max + 1] {
                    if let Ok(end) = u8::try_from(end) {
                        add(end);
                    }
                }
            }
            _ => {}
        }
        let Behavior::Data(effect) = ability.body() else {
            continue;
        };
        effect.any(&|instruction| {
            if let Effect::RollDie(vellum_card::Roll {
                sides,
                results: rows,
                ..
            }) = *instruction
            {
                if highest_face {
                    add(sides - 1);
                    add(sides);
                }
                for end in rows
                    .iter()
                    .flat_map(|row| [row.low.max(1), row.high.min(sides)])
                {
                    add(end);
                }
            }
            // The bonus of a group is not known here, so its dice come up as the ends of the rows
            // do. The lowest result and the die's highest reach the rows beside those.
            if let Effect::Choice(ChoiceEffect::RollGroup(vellum_card::GroupRoll {
                sides,
                then,
                ..
            })) = *instruction
            {
                let tables = then.iter().filter_map(|step| match *step {
                    Effect::Choice(ChoiceEffect::ResultTable(rows)) => Some(rows),
                    _ => None,
                });
                for end in tables.flatten().flat_map(|row| [row.low, row.high]) {
                    add(end.min(sides));
                }
            }
            // Alike dice and a result to reroll them to: the lowest and the highest face.
            if let Effect::Choice(ChoiceEffect::StoreRollResults { sides, .. }) = *instruction {
                add(1);
                add(sides);
            }
            if let Effect::If {
                condition: Condition::RolledAtLeast(n),
                ..
            } = *instruction
            {
                add(n - 1);
                add(n);
            }
            false
        });
    }
    results.into_inner()
}
