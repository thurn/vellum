//! Additional [`ChoiceEffect`] neighbours and choice helpers split from `choices.rs`.

use vellum_card::{
    Amount, ChoiceEffect, CoinFlips, CounterChoice, Effect, Filter, KeywordEffect, LeftRight,
    Modification, Objects, Players, Prompt, Purpose,
};

use super::super::super::super::targets::{Scope, filters_matching};
use super::super::super::accepted;
use super::super::super::operands::{amounts_matching, chooser};
use super::super::super::{leak, leak_slice};
use super::super::amounts;
use super::{Kind, objects_in};

/// Neighbours for the later arms of [`ChoiceEffect`] in `super::neighbours`.
#[allow(clippy::too_many_lines, reason = "one arm per choice")]
pub(super) fn later_neighbours(choice: ChoiceEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    match choice {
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
        // An opponent whatever this attacked, or only one it didn't attack.
        ChoiceEffect::OpponentAtRandom {
            not_attacked_last_combat: spared,
        } => {
            let other = Effect::Choice(ChoiceEffect::OpponentAtRandom {
                not_attacked_last_combat: !spared,
            });
            if accepted(other) {
                add(Kind::EffectPlayers, "any opponent".to_owned(), other);
            }
        }
        ChoiceEffect::OtherOpponentAtRandom => {
            add(
                Kind::EffectPlayers,
                "any opponent".to_owned(),
                Effect::Choice(ChoiceEffect::OpponentAtRandom {
                    not_attacked_last_combat: false,
                }),
            );
        }
        // Only an opponent in place of any player.
        ChoiceEffect::PlayerAtRandom => {
            add(
                Kind::EffectPlayers,
                "only an opponent".to_owned(),
                Effect::Choice(ChoiceEffect::OpponentAtRandom {
                    not_attacked_last_combat: false,
                }),
            );
        }
        ChoiceEffect::AddOneCounterEach(among) => {
            let build = |filter| Effect::Choice(ChoiceEffect::AddOneCounterEach(filter));
            let valid = |filter: Filter| accepted(build(filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        // Any of them, whatever their life totals.
        ChoiceEffect::ChooseWithMostLife(among) => {
            static ANY_OPPONENT: Filter = Filter::Whose(&Players::EachOpponent);
            static ANY_PLAYER: Filter = Filter::Whose(&Players::EachPlayer);
            let any = if among == Players::EachPlayer {
                &ANY_PLAYER
            } else {
                &ANY_OPPONENT
            };
            add(
                Kind::EffectPlayers,
                "any of them".to_owned(),
                vellum_card::effect::build::choose_player_among(Players::You, any),
            );
        }
        ChoiceEffect::DealDamageToCreatureOrPlayer { amount } => {
            for (label, next) in amounts(amount) {
                add(
                    Kind::Amount,
                    label,
                    Effect::Choice(ChoiceEffect::DealDamageToCreatureOrPlayer { amount: next }),
                );
            }
            add(Kind::Keyword, "no damage".to_owned(), Effect::NOTHING);
        }
        // The choice for other permanents.
        ChoiceEffect::ControlAtRandom(permanents) => {
            let random = |objects| Effect::Choice(ChoiceEffect::ControlAtRandom(objects));
            for (name, objects) in objects_in(permanents, &random) {
                add(Kind::EffectObjects, name, random(objects));
            }
        }
        ChoiceEffect::DistributeControlToOpponents(permanents) => {
            let given =
                |objects| Effect::Choice(ChoiceEffect::DistributeControlToOpponents(objects));
            for (name, objects) in objects_in(permanents, &given) {
                add(Kind::EffectObjects, name, given(objects));
            }
        }
        // The mana cost of another permanent.
        ChoiceEffect::AddManaCostOf(permanent) => {
            let of = |objects| Effect::Choice(ChoiceEffect::AddManaCostOf(objects));
            for (name, objects) in objects_in(permanent, &of) {
                add(Kind::EffectObjects, name, of(objects));
            }
        }
        ChoiceEffect::ReturnOneOf { player, among } => {
            let other = if player == Players::You {
                Players::EachOpponent
            } else {
                Players::You
            };
            let changed = Effect::Choice(ChoiceEffect::ReturnOneOf {
                player: other,
                among,
            });
            add(Kind::EffectPlayers, format!("{other:?}"), changed);
        }
        // A copy of each of them, with no choice.
        ChoiceEffect::CreateCopyOfOne { among } => {
            let each = vellum_card::effect::build::create_copy(Players::You, among);
            add(Kind::EffectObjects, "each of them".to_owned(), each);
        }
        // One that the controller alone chooses.
        ChoiceEffect::VoteForOne { among } => {
            let each = Effect::Choose {
                player: Players::You,
                among,
                prompt: Prompt::new(Purpose::Choose).most(1),
                optional: false,
                hidden: false,
            };
            add(Kind::EffectObjects, "chosen by you alone".to_owned(), each);
        }
        // Up to one creature that the controller alone chooses.
        ChoiceEffect::SecretCreatureVote => {
            let each = Effect::Choose {
                player: Players::You,
                among: vellum_card::Objects::All {
                    zone: vellum_card::Zone::Battlefield,
                    filter: vellum_card::Filter::Types(vellum_card::Types::CREATURE),
                },
                prompt: Prompt::new(Purpose::Choose).most(1),
                optional: true,
                hidden: false,
            };
            add(Kind::EffectObjects, "chosen by you alone".to_owned(), each);
        }
        ChoiceEffect::ExilePiles { down, up, then } => {
            if down > 0 {
                let fewer = Effect::Choice(ChoiceEffect::ExilePiles {
                    down: down - 1,
                    up,
                    then,
                });
                add(Kind::Amount, format!("top {} face down", down - 1), fewer);
            }
            if up > 0 {
                let fewer = Effect::Choice(ChoiceEffect::ExilePiles {
                    down,
                    up: up - 1,
                    then,
                });
                add(Kind::Amount, format!("top {} face up", up - 1), fewer);
            }
        }
        ChoiceEffect::MayCopyCardThatLeft {
            objects,
            matching,
            duration,
        } => {
            let other = if duration == vellum_card::Duration::EndOfTurn {
                vellum_card::Duration::Indefinite
            } else {
                vellum_card::Duration::EndOfTurn
            };
            add(
                Kind::ModifyDuration,
                format!("{other:?}"),
                Effect::Choice(ChoiceEffect::MayCopyCardThatLeft {
                    objects,
                    matching,
                    duration: other,
                }),
            );
        }
        ChoiceEffect::ExileThroughValue { players, threshold } => {
            if threshold > 0 {
                let lower = Effect::Choice(ChoiceEffect::ExileThroughValue {
                    players,
                    threshold: threshold - 1,
                });
                add(Kind::Amount, format!("threshold {}", threshold - 1), lower);
            }
        }
        ChoiceEffect::CastWithinOrHand { card, ceiling } => {
            let _ = ceiling;
            let to_hand = Effect::ReturnToHand(card);
            add(
                Kind::EffectObjects,
                "always put into hand".to_owned(),
                to_hand,
            );
        }
        // Each way up without the choice, and the choice for other cards.
        ChoiceEffect::ReturnEitherFace(cards) => {
            let down = Effect::Keyword(leak(KeywordEffect::ReturnFaceDown(cards)));
            let halves = [
                ("face up only", Effect::ReturnToBattlefield(cards)),
                ("face down only", down),
            ];
            for (name, half) in halves {
                add(Kind::SearchFilter, name.to_owned(), half);
            }
            let either = |cards| Effect::Choice(ChoiceEffect::ReturnEitherFace(cards));
            for (name, cards) in objects_in(cards, &either) {
                add(Kind::EffectObjects, name, either(cards));
            }
        }
        ChoiceEffect::SeparatePermanents {
            separator,
            whose,
            among,
            chooser,
        } => {
            let build = |separator, among, chooser| {
                Effect::Choice(ChoiceEffect::SeparatePermanents {
                    separator,
                    whose,
                    among,
                    chooser,
                })
            };
            if separator != chooser {
                let swapped = build(chooser, among, separator);
                add(Kind::EffectPlayers, "roles swapped".to_owned(), swapped);
            }
            let valid = |filter: Filter| accepted(build(separator, filter, chooser));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(separator, changed, chooser));
            }
        }
        // By other players, and among other permanents.
        ChoiceEffect::Counters(CounterChoice::PutCounterSacrificeRest {
            players,
            among,
            kind,
        }) => {
            let build = |players, among| {
                Effect::Choice(ChoiceEffect::Counters(
                    CounterChoice::PutCounterSacrificeRest {
                        players,
                        among,
                        kind,
                    },
                ))
            };
            for (name, players) in chooser(players) {
                add(Kind::EffectPlayers, name, build(players, among));
            }
            let valid = |filter: Filter| accepted(build(players, filter));
            for (name, changed) in filters_matching(among, Scope::Battlefield, &valid) {
                add(Kind::SearchFilter, name, build(players, changed));
            }
        }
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
