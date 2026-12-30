//! Openings for costs that remove X, any number of or all the counters of a kind from their own
//! permanent ([`vellum_card::Removed`]), which starts with some of them.

use vellum_card::{AbilityKind, CardDef, CounterKind, FaceIx, ManaCost, Removed};
use vellum_scenario::{Action, P0};
use vellum_scenario_types::ME;

use super::targeted::prepare_non_stack_targets;
use super::{Opening, lands_for_mana_spent};
use crate::derive::play::Stimulus;
use crate::derive::position::Place;

/// For each such cost, start with three counters and remove two of them, or all where the card
/// says so, with exactly the lands that pay any mana in the cost. One counter stays for X and any
/// number, so an ability that removes one or all of them ends elsewhere. Then let the ability
/// resolve, or leave the mana it makes in the pool.
pub(in crate::derive) fn counted_counter_openings(def: &'static CardDef) -> Vec<Opening> {
    let place = Place::Battlefield(FaceIx::FRONT);
    let mut openings = Vec::new();
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let Ok(index) = u8::try_from(i) else {
            continue;
        };
        let cost = ability.cost();
        let Some((kind, removed)) = cost.removes_counted() else {
            continue;
        };
        let fixed = ManaCost { x: 0, ..cost.mana };
        let Some(lands) = lands_for_mana_spent(fixed, ManaCost::NONE) else {
            continue;
        };
        let which = match removed {
            Removed::All => "all",
            Removed::X | Removed::AnyNumber | Removed::Exactly(_) | Removed::For(_) => "two",
        };
        let mut out = Opening::new(
            def,
            place,
            format!(
                "remove {which} {} counters for ability {index}",
                kind.name()
            ),
        );
        out.fund(def, &lands);
        prepare_non_stack_targets(&mut out, def, place, ability);
        // A planeswalker has its printed loyalty.
        if kind != CounterKind::Loyalty {
            let mine = &mut out.start.setup.players[P0.index()];
            let mut board = mine.permanents.to_vec();
            for source in board.iter_mut().filter(|p| p.card == def.name) {
                *source = source.counters(kind, 3);
            }
            mine.permanents = Vec::leak(board);
        }
        out.stimuli
            .push(Stimulus::Try(Action::activate(P0, def.name, index)));
        if removed != Removed::All {
            out.stimuli.push(Stimulus::Aim(ME.x(2)));
        }
        // What is left in the pool shows the mana. Anything else resolves.
        if ability.kind() == AbilityKind::Mana {
            out.stimuli.push(Stimulus::Keep);
        }
        openings.push(out);
    }
    openings
}
