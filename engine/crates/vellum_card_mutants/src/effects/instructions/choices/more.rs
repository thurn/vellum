//! Additional [`ChoiceEffect`] neighbours and choice helpers split from `choices.rs`.

use vellum_card::{
    Amount, ChoiceEffect, CoinFlips, Effect, Filter, LeftRight, Modification, Objects, Players,
    Prompt,
};

use super::super::super::super::targets::{Scope, filters_matching};
use super::super::super::accepted;
use super::super::super::operands::amounts_matching;
use super::super::super::{leak, leak_slice};
use super::{Kind, objects_in};

/// Neighbours for the later arms of [`ChoiceEffect`] in `super::neighbours`.
#[allow(clippy::too_many_lines, reason = "one arm per choice")]
pub(super) fn later_neighbours(choice: ChoiceEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    match choice {
        // One pile more or fewer, and the separation of other permanents.
        ChoiceEffect::SeparatePermanentsRandom { piles, among } => {
            let build = |piles, among| {
                Effect::Choice(ChoiceEffect::SeparatePermanentsRandom { piles, among })
            };
            for (name, piles) in [("one pile more", piles + 1), ("one pile fewer", piles - 1)] {
                let changed = build(piles, among);
                if accepted(changed) {
                    add(Kind::Amount, name.to_owned(), changed);
                }
            }
            let valid = |filter: Filter| accepted(build(piles, filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(piles, changed));
            }
        }
        ChoiceEffect::SeparateObjects {
            objects,
            separator,
            chooser,
            chosen_zone,
            chosen_under_chooser,
            other_zone,
        } => {
            let swapped = Effect::Choice(ChoiceEffect::SeparateObjects {
                objects,
                separator: chooser,
                chooser: separator,
                chosen_zone,
                chosen_under_chooser,
                other_zone,
            });
            if accepted(swapped) {
                add(Kind::EffectPlayers, "roles swapped".to_owned(), swapped);
            }
        }
        // The division of other creatures.
        ChoiceEffect::LeftRight(LeftRight::Divide { among }) => {
            let build =
                |among| Effect::Choice(ChoiceEffect::LeftRight(LeftRight::Divide { among }));
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        // A label for other creatures.
        ChoiceEffect::LeftRight(LeftRight::LabelAttackers { attackers }) => {
            let build = |attackers| {
                Effect::Choice(ChoiceEffect::LeftRight(LeftRight::LabelAttackers {
                    attackers,
                }))
            };
            for (name, attackers) in objects_in(attackers, &build) {
                add(Kind::EffectObjects, name, build(attackers));
            }
        }
        // One card name fewer to choose, each in turn.
        ChoiceEffect::ChooseUnchosenCardCopy(names) => {
            for (i, left_out) in names.iter().enumerate() {
                let mut names = names.to_vec();
                names.remove(i);
                let fewer = Effect::Choice(ChoiceEffect::ChooseUnchosenCardCopy(leak_slice(names)));
                if accepted(fewer) {
                    add(Kind::SearchFilter, format!("without {left_out}"), fewer);
                }
            }
        }
        // A guess about a neighbouring amount.
        ChoiceEffect::GuessAbove { player, over } => {
            let build = |over: Amount| {
                Effect::Choice(ChoiceEffect::GuessAbove {
                    player,
                    over: leak(over),
                })
            };
            for (name, changed) in amounts_matching(*over, &|over| accepted(build(over))) {
                add(Kind::Amount, name, build(changed));
            }
        }
        // One number fewer or more to choose at the top of the range.
        ChoiceEffect::GuessUnused { first, last } => {
            for near in [last - 1, last + 1] {
                let changed = Effect::Choice(ChoiceEffect::GuessUnused { first, last: near });
                if accepted(changed) {
                    add(Kind::Amount, format!("{first} through {near}"), changed);
                }
            }
        }
        // One coin fewer or more to choose at each end, and one flip fewer to win.
        ChoiceEffect::FlipCoinsRange(&flips) => {
            let at_least = CoinFlips {
                min: flips.min + 1,
                ..flips
            };
            let at_most = CoinFlips {
                max: flips.max - 1,
                ..flips
            };
            let won = flips.if_all_won.map(|(n, effect)| CoinFlips {
                if_all_won: Some((n - 1, effect)),
                ..flips
            });
            // Of a fixed number of coins, one more and one fewer.
            let coins = |n| {
                (flips.fixed().is_some()).then_some(CoinFlips {
                    min: n,
                    max: n,
                    ..flips
                })
            };
            let neighbours = [
                ("one coin more", coins(flips.max + 1)),
                ("one coin fewer", coins(flips.min - 1)),
                ("one more at least", Some(at_least)),
                ("one fewer at most", Some(at_most)),
                ("one flip fewer won", won),
            ];
            for (name, flips) in neighbours {
                let Some(flips) = flips else { continue };
                let effect = Effect::flip_coins(Box::leak(Box::new(flips)));
                if accepted(effect) {
                    add(Kind::Amount, name.to_owned(), effect);
                }
            }
        }
        // Each option alone, with the others left out, is no longer a choice.
        ChoiceEffect::ModifyOneOf {
            objects,
            duration,
            options,
        } => {
            for i in 0..options.len() {
                let mut left = options.to_vec();
                left.remove(i);
                let fewer = Effect::Choice(ChoiceEffect::ModifyOneOf {
                    objects,
                    duration,
                    options: leak_slice(left),
                });
                if accepted(fewer) {
                    add(Kind::SearchFilter, format!("without option {i}"), fewer);
                }
            }
        }
        ChoiceEffect::CreateOneOf { tokens } => {
            for (i, left_out) in tokens.iter().enumerate() {
                let mut tokens = tokens.to_vec();
                tokens.remove(i);
                let tokens = leak_slice(tokens);
                let fewer = Effect::Choice(ChoiceEffect::CreateOneOf { tokens });
                if accepted(fewer) {
                    add(
                        Kind::SearchFilter,
                        format!("without {}", left_out.name),
                        fewer,
                    );
                }
            }
        }
        _ => {}
    }
}

/// The other players a choice of a card in each graveyard could ask about.
pub(super) fn in_each_graveyard(
    players: Players,
    among: Filter,
    prompt: Prompt,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let (name, others) = if players == Players::EachPlayer {
        ("each opponent", Players::EachOpponent)
    } else {
        ("each player", Players::EachPlayer)
    };
    let changed = Effect::Choice(ChoiceEffect::ChooseCardInEachGraveyard {
        players: others,
        among,
        prompt,
    });
    add(Kind::EffectPlayers, name.to_owned(), changed);
}

/// Whether the first of `steps` chooses a value that the next one would ask the same player for
/// without it: "Choose a basic land type. Each land you control becomes that type" does what "each
/// land you control becomes the basic land type of your choice" does
/// ([`Modification::Chosen`]), so dropping the choice changes nothing.
pub(in crate::effects::instructions) fn asks_again(steps: &[Effect]) -> bool {
    let [
        Effect::ChooseValue {
            player: Players::You,
            kind: chosen,
            among: None,
        },
        Effect::Modify { modifications, .. },
        ..,
    ] = steps
    else {
        return false;
    };
    (modifications.iter())
        .any(|part| matches!(part, Modification::Chosen { kind, .. } if kind == chosen))
}

pub(in crate::effects::instructions) fn choose(
    player: Players,
    among: Objects,
    prompt: Prompt,
    optional: bool,
    hidden: bool,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    // A hidden pick is optional (`Malformed::Chosen`), so it is not made required.
    if !hidden {
        let name = if optional { "required" } else { "optional" };
        add(
            Kind::ChoiceOptional,
            name.to_owned(),
            Effect::Choose {
                player,
                among,
                prompt,
                optional: !optional,
                hidden,
            },
        );
    }
    if optional {
        let name = if hidden { "revealed" } else { "hidden" };
        add(
            Kind::ChoiceVisibility,
            name.to_owned(),
            Effect::Choose {
                player,
                among,
                prompt,
                optional,
                hidden: !hidden,
            },
        );
    }
    let choose = |among| Effect::Choose {
        player,
        among,
        prompt,
        optional,
        hidden,
    };
    for (name, among) in objects_in(among, &choose) {
        add(
            Kind::EffectObjects,
            name,
            Effect::Choose {
                player,
                among,
                prompt,
                optional,
                hidden,
            },
        );
    }
}
