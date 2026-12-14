//! Small rule-change neighbour tables split out of `continuous.rs`.

use vellum_card::{Governed, PlayerRules};

use super::Neighbours;

pub(super) fn player_rule_neighbours(changes: PlayerRules) -> Neighbours<Governed> {
    let bits = [
        PlayerRules::LIFE_CANT_CHANGE,
        PlayerRules::PROTECTION_FROM_EVERYTHING,
    ];
    bits.into_iter()
        .enumerate()
        .filter(|&(_, bit)| changes.contains(bit))
        .map(|(index, _)| {
            let other = bits[1 - index];
            let action = if changes.contains(other) {
                "drop"
            } else {
                "swap"
            };
            (
                format!("{action} player rule {index}"),
                Governed::Player(other),
            )
        })
        .collect()
}

pub(super) fn skipped_steps(step: vellum_card::TurnStep) -> Neighbours<Governed> {
    [
        vellum_card::TurnStep::Untap,
        vellum_card::TurnStep::Upkeep,
        vellum_card::TurnStep::Draw,
    ]
    .into_iter()
    .filter(|&other| other != step)
    .map(|other| (format!("skip {other:?}"), Governed::TakeStep(other)))
    .collect()
}
