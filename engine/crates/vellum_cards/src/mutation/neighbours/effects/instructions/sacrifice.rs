//! Neighbours of instructions to exile or sacrifice objects.

use vellum_card::{Effect, Objects};

use super::super::super::Kind;
use super::super::super::operands::{chooser, player_count, players};

/// A fixed reference such as "this creature" may have no legal replacement.
/// In that case, omit the removal itself. The object still has no neighbour.
pub(super) fn removal(
    which: Objects,
    build: fn(Objects) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let found = super::objects_in(which, &build);
    if found.is_empty() {
        add(
            Kind::SequenceStep,
            "omit the removal".to_owned(),
            Effect::NOTHING,
        );
    }
    for (name, other) in found {
        add(Kind::EffectObjects, name, build(other));
    }
}

pub(super) fn neighbours(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    if let Effect::SacrificeChosen {
        player,
        filter,
        count,
        distinct_types,
        other,
    } = effect
    {
        let build = |player, count| Effect::SacrificeChosen {
            player,
            filter,
            count,
            distinct_types,
            other,
        };
        if distinct_types.is_empty() {
            player_count(player, count, build, add);
        } else {
            // The count is fixed by the number of distinct types.
            for (name, player) in players(player) {
                add(Kind::EffectPlayers, name, build(player, count));
            }
        }
    }
    if let Effect::KeepByTypeSacrificeRest {
        players,
        among,
        types,
    } = effect
    {
        for (name, players) in chooser(players) {
            add(
                Kind::EffectPlayers,
                name,
                Effect::KeepByTypeSacrificeRest {
                    players,
                    among,
                    types,
                },
            );
        }
    }
}
