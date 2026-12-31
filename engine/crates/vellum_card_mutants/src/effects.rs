//! Neighbours of the instructions in an ability's effect.
use std::cell::RefCell;
use std::rc::Rc;

use super::{Kind, at as at_node, leak, leak_slice, noted, operands};
use vellum_card::{ChoiceEffect, CoinFlips, DieResult, Effect, JointChoice, Objects, Stop};

/// Whether an instruction put in place of the one being examined leaves a definition that
/// the definition check accepts.
pub(super) type Valid = Rc<dyn Fn(Effect) -> bool>;

thread_local! {
    /// The check for the instruction being examined, or `None` where nothing places it in a
    /// whole definition, and every replacement is kept.
    static VALID: RefCell<Option<Valid>> = const { RefCell::new(None) };
    /// The objects the instruction before the one being examined acted on, which
    /// [`vellum_card::Objects::Those`] names too.
    static BEFORE: std::cell::Cell<Option<Objects>> = const { std::cell::Cell::new(None) };
}

/// Runs `f` with the objects step `i - 1` of `steps` acted on as [`before`]'s.
fn following<R>(steps: &[Effect], i: usize, f: impl FnOnce() -> R) -> R {
    let previous = i.checked_sub(1).and_then(|j| steps[j].operands().objects);
    let outer = BEFORE.replace(previous.copied());
    let out = f();
    BEFORE.set(outer);
    out
}

/// The objects the step before the one being examined acted on, if it named them.
pub(super) fn before() -> Option<Objects> {
    BEFORE.get()
}

/// Runs `f` with `valid` as the check for the instruction being examined.
pub(super) fn checking<R>(valid: Option<Valid>, f: impl FnOnce() -> R) -> R {
    let outer = VALID.replace(valid);
    let out = f();
    VALID.set(outer);
    out
}

/// Whether `changed`, in place of the instruction being examined, leaves a definition the check
/// accepts. A mutant the check refuses is no mutant, so a site counts only those it accepts.
pub(super) fn accepted(changed: Effect) -> bool {
    VALID
        .with_borrow(Clone::clone)
        .is_none_or(|valid| valid(changed))
}

/// The check for an instruction that `rebuild` puts in place of a child of the one being
/// examined.
fn nested(rebuild: &Rc<dyn Fn(&'static Effect) -> Effect>) -> Option<Valid> {
    let outer = VALID.with_borrow(Clone::clone)?;
    let rebuild = Rc::clone(rebuild);
    Some(Rc::new(move |changed| outer(rebuild(leak(changed)))))
}

mod instructions;
mod walking;

use instructions::local;
pub(super) use instructions::mana_products;
pub(crate) use walking::instead_of_loss;
use walking::{
    branches, coin_flip_children, recorded, roll_die_children, row_children, visit_child,
};

/// Each neighbour of each node of `effect`, at `at`: the node, the neighbour and the whole
/// effect with that node replaced.
#[allow(clippy::too_many_lines)] // One exhaustive match, an arm per effect that holds others.
pub(super) fn effect_neighbours(
    effect: &'static Effect,
    at: &str,
    out: &mut Vec<(String, Kind, String, Effect)>,
) {
    for (kind, neighbour, changed) in recorded(effect, at) {
        out.push((at.to_owned(), kind, neighbour, changed));
    }
    let mut child = |inner: &'static Effect, at: String, rebuild: Rebuild| {
        visit_child(inner, &at, &rebuild, out);
    };
    match *effect {
        Effect::Sequence(effects) => {
            for (i, step) in effects.iter().enumerate() {
                let rebuild = Rc::new(move |changed: &'static Effect| {
                    let mut steps = effects.to_vec();
                    steps[i] = *changed;
                    Effect::Sequence(leak_slice(steps))
                });
                following(effects, i, || {
                    child(step, format!("{at}, step {i}"), rebuild);
                });
            }
        }
        Effect::If {
            condition,
            then,
            otherwise,
        } => {
            branches(condition, then, otherwise, at, &mut child);
        }
        Effect::May { player, effect } => {
            child(
                effect,
                format!("{at}, inside"),
                Rc::new(move |effect| Effect::May { player, effect }),
            );
        }
        Effect::Unless {
            effect,
            player,
            cost,
        } => {
            child(
                effect,
                format!("{at}, inside"),
                Rc::new(move |effect| Effect::Unless {
                    effect,
                    player,
                    cost,
                }),
            );
        }
        Effect::UnlessAny {
            effect,
            players,
            cost,
        } => {
            child(
                effect,
                format!("{at}, inside"),
                Rc::new(move |effect| Effect::UnlessAny {
                    effect,
                    players,
                    cost,
                }),
            );
        }
        Effect::EachMayPay {
            players,
            cost,
            then_unpaid,
        } => {
            child(
                then_unpaid,
                format!("{at}, for those who did not pay"),
                Rc::new(move |then_unpaid| Effect::EachMayPay {
                    players,
                    cost,
                    then_unpaid,
                }),
            );
        }
        Effect::ForEachPlayer {
            players,
            starting_with_you,
            effect,
        } => {
            child(
                effect,
                format!("{at}, inside"),
                Rc::new(move |effect| Effect::ForEachPlayer {
                    players,
                    starting_with_you,
                    effect,
                }),
            );
        }
        Effect::ForLinkedPlayer(effect) => {
            child(
                effect,
                format!("{at}, for the linked player"),
                Rc::new(Effect::ForLinkedPlayer),
            );
        }
        Effect::OwnersPut(effect) => {
            child(
                effect,
                format!("{at}, by their owners"),
                Rc::new(Effect::OwnersPut),
            );
        }
        Effect::FirstWilling(players, accept, decline) => {
            child(
                accept,
                format!("{at}, if a player does"),
                Rc::new(move |accept| Effect::FirstWilling(players, accept, decline)),
            );
            child(
                decline,
                format!("{at}, otherwise"),
                Rc::new(move |decline| Effect::FirstWilling(players, accept, decline)),
            );
        }
        Effect::ReplaceNextDraw {
            player,
            instead,
            lasting,
        } => {
            child(
                instead,
                format!("{at}, instead of the draw"),
                Rc::new(move |instead| Effect::ReplaceNextDraw {
                    player,
                    instead,
                    lasting,
                }),
            );
        }
        Effect::Keyword(vellum_card::KeywordEffect::NextTime(
            vellum_card::NextTime::LoseGame { instead },
        )) => {
            child(
                instead,
                format!("{at}, instead of the loss"),
                Rc::new(instead_of_loss),
            );
        }
        Effect::ForEachObject { objects, effect } => {
            child(
                effect,
                format!("{at}, inside"),
                Rc::new(move |effect| Effect::ForEachObject { objects, effect }),
            );
        }
        Effect::ForEachTarget { spec, effect } => {
            child(
                effect,
                format!("{at}, inside"),
                Rc::new(move |effect| Effect::ForEachTarget { spec, effect }),
            );
        }
        Effect::WithSavedCount(count, body) => {
            child(
                body,
                format!("{at}, with the saved count"),
                Rc::new(move |body| Effect::WithSavedCount(count, body)),
            );
        }
        Effect::Choice(ChoiceEffect::Vote { options, then }) => {
            child(
                then,
                format!("{at}, after the vote"),
                Rc::new(move |then| Effect::Choice(ChoiceEffect::Vote { options, then })),
            );
        }
        Effect::Choice(ChoiceEffect::ForEachVote { option, then }) => {
            child(
                then,
                format!("{at}, for each vote"),
                Rc::new(move |then| Effect::for_each_vote(option, then)),
            );
        }
        Effect::Choice(ChoiceEffect::SecretVote { options, then }) => {
            child(
                then,
                format!("{at}, after the vote"),
                Rc::new(move |then| Effect::Choice(ChoiceEffect::SecretVote { options, then })),
            );
        }
        Effect::Choice(ChoiceEffect::WithOpponent { eligible, then }) => {
            child(
                then,
                format!("{at}, with the chosen opponent"),
                Rc::new(move |then| Effect::Choice(ChoiceEffect::WithOpponent { eligible, then })),
            );
        }
        Effect::Choice(ChoiceEffect::SecretVoteForPlayers { then }) => {
            child(
                then,
                format!("{at}, after the vote"),
                Rc::new(Effect::secret_vote_for_players),
            );
        }
        Effect::Choice(ChoiceEffect::SecretVoteForCreatures { among, then }) => {
            child(
                then,
                format!("{at}, after the vote"),
                Rc::new(move |then| Effect::secret_vote_for_creatures(among, then)),
            );
        }
        Effect::Choice(ChoiceEffect::VoteForCards { among, then }) => {
            child(
                then,
                format!("{at}, after the vote"),
                Rc::new(move |then| Effect::Choice(ChoiceEffect::VoteForCards { among, then })),
            );
        }
        Effect::Choice(ChoiceEffect::CollectOptions {
            players,
            chooser,
            options,
            effects,
        }) => {
            for (i, answer) in effects.iter().enumerate() {
                let rebuild = Rc::new(move |changed: &'static Effect| {
                    let mut answers = effects.to_vec();
                    answers[i] = *changed;
                    Effect::collect_options(players, chooser, options, leak_slice(answers))
                });
                child(answer, format!("{at}, answer {i}"), rebuild);
            }
        }
        Effect::Choice(ChoiceEffect::Joint(JointChoice::DistinctPlayers(effects))) => {
            for (i, one) in effects.iter().enumerate() {
                let rebuild = Rc::new(move |changed: &'static Effect| {
                    let mut each = effects.to_vec();
                    each[i] = *changed;
                    vellum_card::prelude::distinct_players(leak_slice(each))
                });
                child(one, format!("{at}, player {i}"), rebuild);
            }
        }
        Effect::Choice(ChoiceEffect::ModifyInChosenOrder {
            player,
            objects,
            then,
        }) => {
            child(
                then,
                format!("{at}, for each in order"),
                Rc::new(move |then| {
                    Effect::Choice(ChoiceEffect::ModifyInChosenOrder {
                        player,
                        objects,
                        then,
                    })
                }),
            );
        }
        Effect::Choice(ChoiceEffect::JoinMana { then }) => {
            child(
                then,
                format!("{at}, after the payments"),
                Rc::new(Effect::join_mana),
            );
        }
        Effect::ForEachColor(body) => {
            child(
                body,
                format!("{at}, for each color"),
                Rc::new(Effect::ForEachColor),
            );
        }
        Effect::OneOf(effects) => {
            for (i, choice) in effects.iter().enumerate() {
                let rebuild = Rc::new(move |changed: &'static Effect| {
                    let mut choices = effects.to_vec();
                    choices[i] = *changed;
                    Effect::OneOf(leak_slice(choices))
                });
                child(choice, format!("{at}, choice {i}"), rebuild);
            }
        }
        Effect::Choice(ChoiceEffect::OneOfBy {
            player,
            effects,
            villainous: true,
        }) => {
            for (i, choice) in effects.iter().enumerate() {
                let rebuild = Rc::new(move |changed: &'static Effect| {
                    let mut choices = effects.to_vec();
                    choices[i] = *changed;
                    Effect::Choice(ChoiceEffect::OneOfBy {
                        player,
                        effects: leak_slice(choices),
                        villainous: true,
                    })
                });
                child(choice, format!("{at}, choice {i}"), rebuild);
            }
        }
        Effect::ExileUntil {
            player,
            matching,
            when_found,
        } => {
            child(
                when_found,
                format!("{at}, when found"),
                Rc::new(move |when_found| Effect::ExileUntil {
                    player,
                    matching,
                    when_found,
                }),
            );
        }
        Effect::Discover {
            player,
            value,
            then: Some(then),
        } => {
            child(
                then,
                format!("{at}, of the discovered card"),
                Rc::new(move |then| Effect::Discover {
                    player,
                    value,
                    then: Some(then),
                }),
            );
        }
        Effect::Repeat { player, body, stop } => {
            child(
                body,
                format!("{at}, inside"),
                Rc::new(move |body| Effect::Repeat { player, body, stop }),
            );
            if let Stop::UnlessThen { condition, then } = stop {
                let rebuild: Rebuild = Rc::new(move |then| Effect::Repeat {
                    player,
                    body,
                    stop: Stop::UnlessThen { condition, then },
                });
                let at = format!("{at}, then");
                if body.any(&|e| matches!(e, Effect::Reveal(Objects::LibraryTop { .. }))) {
                    after_reveal(then, &at, &rebuild, out);
                } else {
                    visit_child(then, &at, &rebuild, out);
                }
            }
        }
        Effect::Throw(throw) => {
            for (i, step) in throw.hit.iter().enumerate() {
                let rebuild = Rc::new(move |changed: &'static Effect| {
                    let mut hit = throw.hit.to_vec();
                    hit[i] = *changed;
                    Effect::Throw(leak(vellum_card::Throw {
                        hit: leak_slice(hit),
                        ..*throw
                    }))
                });
                following(throw.hit, i, || {
                    child(step, format!("{at}, hit {i}"), rebuild);
                });
            }
        }
        Effect::RollDie(roll) => roll_die_children(roll, at, out),
        Effect::Choice(ChoiceEffect::ResultTable(results)) => {
            row_children(results, at, &Effect::result_table, out);
        }
        Effect::Choice(ChoiceEffect::ClaimPrize(prize)) => child(
            prize,
            format!("{at}, the prize"),
            Rc::new(Effect::claim_prize),
        ),
        Effect::Choice(ChoiceEffect::RollGroup(vellum_card::GroupRoll {
            players,
            count,
            sides,
            bonus,
            highest_only,
            then,
        })) => {
            for (i, step) in then.iter().enumerate() {
                let rebuild: Rebuild = Rc::new(move |changed| {
                    let mut steps = then.to_vec();
                    steps[i] = *changed;
                    Effect::Choice(ChoiceEffect::RollGroup(vellum_card::GroupRoll {
                        players,
                        count,
                        sides,
                        bonus,
                        highest_only,
                        then: leak_slice(steps),
                    }))
                });
                visit_child(step, &format!("{at}, after the rolls {i}"), &rebuild, out);
            }
        }
        Effect::Choice(ChoiceEffect::FlipCoinsRange(flips)) => {
            coin_flip_children(*flips, at, out);
        }
        Effect::Choice(ChoiceEffect::FlipPair {
            both_heads,
            both_tails,
        }) => {
            let heads: Rebuild = Rc::new(move |heads| Effect::flip_pair(heads, both_tails));
            visit_child(both_heads, &format!("{at}, both heads"), &heads, out);
            let tails: Rebuild = Rc::new(move |tails| Effect::flip_pair(both_heads, tails));
            visit_child(both_tails, &format!("{at}, both tails"), &tails, out);
        }
        Effect::Choice(ChoiceEffect::FlipForOpponents { won, lost }) => {
            let wins: Rebuild = Rc::new(move |wins| Effect::flip_for_opponents(wins, lost));
            visit_child(won, &format!("{at}, the flips won"), &wins, out);
            let losses: Rebuild = Rc::new(move |losses| Effect::flip_for_opponents(won, losses));
            visit_child(lost, &format!("{at}, the flips lost"), &losses, out);
        }
        Effect::Choice(ChoiceEffect::AssignPair { first, other }) => {
            let chosen: Rebuild = Rc::new(move |chosen| Effect::assign_pair(chosen, other));
            visit_child(first, &format!("{at}, the chosen result"), &chosen, out);
            let rest: Rebuild = Rc::new(move |rest| Effect::assign_pair(first, rest));
            visit_child(other, &format!("{at}, the other result"), &rest, out);
        }
        Effect::Choice(ChoiceEffect::Joint(JointChoice::OfferEach {
            players,
            action,
            per_acceptance,
        })) => {
            let took: Rebuild = Rc::new(move |took| {
                vellum_card::prelude::offer_each(players, took, per_acceptance)
            });
            visit_child(action, &format!("{at}, the offer"), &took, out);
            let paid: Rebuild =
                Rc::new(move |paid| vellum_card::prelude::offer_each(players, action, paid));
            visit_child(per_acceptance, &format!("{at}, the reward"), &paid, out);
        }
        Effect::Choice(ChoiceEffect::FlipUntilLossOrStop { rewards }) => {
            for (place, reward) in rewards.iter().enumerate() {
                let rebuild: Rebuild = Rc::new(move |changed| {
                    let mut rewards = rewards;
                    rewards[place] = Box::leak(Box::new(changed));
                    Effect::Choice(ChoiceEffect::FlipUntilLossOrStop { rewards })
                });
                visit_child(
                    reward,
                    &format!("{at}, {} or more won", place + 1),
                    &rebuild,
                    out,
                );
            }
        }
        Effect::Choice(ChoiceEffect::SecretPlayerVote { opponent, you }) => {
            let theirs: Rebuild = Rc::new(move |theirs| Effect::secret_player_vote(theirs, you));
            let at_theirs = format!("{at}, for each vote for an opponent");
            visit_child(opponent, &at_theirs, &theirs, out);
            let yours: Rebuild = Rc::new(move |yours| Effect::secret_player_vote(opponent, yours));
            visit_child(you, &format!("{at}, for each vote for you"), &yours, out);
        }
        Effect::Choice(ChoiceEffect::SecretBinary {
            options,
            unanimous: [first, second],
            mixed_first,
        }) => {
            let build =
                move |first, second, mixed| Effect::secret_binary(options, [first, second], mixed);
            let changed: Rebuild = Rc::new(move |first| build(first, second, mixed_first));
            visit_child(first, &format!("{at}, all chose the first"), &changed, out);
            let changed: Rebuild = Rc::new(move |second| build(first, second, mixed_first));
            visit_child(
                second,
                &format!("{at}, all chose the second"),
                &changed,
                out,
            );
            let changed: Rebuild = Rc::new(move |mixed| build(first, second, mixed));
            visit_child(mixed_first, &format!("{at}, choices differ"), &changed, out);
        }
        _ => {}
    }
}

type Rebuild = Rc<dyn Fn(&'static Effect) -> Effect>;

/// A reveal leaves the top card in place. Redirecting the following move to
/// the source would reveal the same card forever. Change only the destination
/// and record the fixed reference to the revealed cards as covered.
fn after_reveal(
    action: &'static Effect,
    at: &str,
    rebuild: &Rebuild,
    out: &mut Vec<(String, Kind, String, Effect)>,
) {
    let alternative = match action {
        Effect::PutIntoGraveyard(Objects::Those) => Some(("exile", Effect::Exile(Objects::Those))),
        Effect::Exile(Objects::Those) => Some((
            "put into graveyard",
            Effect::PutIntoGraveyard(Objects::Those),
        )),
        _ => None,
    };
    let changed = alternative
        .map(|(name, effect)| (name, rebuild(leak(effect))))
        .filter(|&(_, effect)| accepted(effect));
    super::covered(
        at,
        |visit| action.walk(visit),
        || {
            noted("Effect", action, usize::from(changed.is_some()));
            if matches!(
                action,
                Effect::PutIntoGraveyard(Objects::Those) | Effect::Exile(Objects::Those)
            ) {
                operands::fixed_object(Objects::Those);
            }
        },
    );
    if let Some((name, effect)) = changed {
        out.push((at.to_owned(), Kind::Destination, name.to_owned(), effect));
    }
}
