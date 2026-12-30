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

use instructions::local;
pub(super) use instructions::mana_products;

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

fn branches(
    condition: vellum_card::Condition,
    then: &'static Effect,
    otherwise: Option<&'static Effect>,
    at: &str,
    child: &mut impl FnMut(&'static Effect, String, Rebuild),
) {
    child(
        then,
        format!("{at}, then"),
        Rc::new(move |then| Effect::If {
            condition,
            then,
            otherwise,
        }),
    );
    if let Some(otherwise) = otherwise {
        child(
            otherwise,
            format!("{at}, otherwise"),
            Rc::new(move |otherwise| Effect::If {
                condition,
                then,
                otherwise: Some(otherwise),
            }),
        );
    }
}

fn visit_child(
    child: &'static Effect,
    at: &str,
    rebuild: &Rebuild,
    out: &mut Vec<(String, Kind, String, Effect)>,
) {
    let mut inner = Vec::new();
    checking(nested(rebuild), || {
        effect_neighbours(child, at, &mut inner);
    });
    for (node, kind, neighbour, changed) in inner {
        out.push((node, kind, neighbour, rebuild(leak(changed))));
    }
}

fn roll_die_children(
    roll: vellum_card::Roll,
    at: &str,
    out: &mut Vec<(String, Kind, String, Effect)>,
) {
    for (i, step) in roll.zero_or_less.iter().enumerate() {
        let rebuild: Rebuild = Rc::new(move |changed| {
            let mut steps = roll.zero_or_less.to_vec();
            steps[i] = *changed;
            Effect::RollDie(vellum_card::Roll {
                zero_or_less: leak_slice(steps),
                ..roll
            })
        });
        visit_child(step, &format!("{at}, <=0 step {i}"), &rebuild, out);
    }
    let with_rows = move |results| Effect::RollDie(vellum_card::Roll { results, ..roll });
    row_children(roll.results, at, &with_rows, out);
}

/// The neighbours of what each row of a results table does.
fn row_children(
    results: &'static [DieResult],
    at: &str,
    with_rows: &(impl Fn(&'static [DieResult]) -> Effect + Copy + 'static),
    out: &mut Vec<(String, Kind, String, Effect)>,
) {
    let with_rows = *with_rows;
    for (row, result) in results.iter().enumerate() {
        for (i, step) in result.effect.iter().enumerate() {
            let rebuild: Rebuild = Rc::new(move |changed| {
                let mut steps = result.effect.to_vec();
                steps[i] = *changed;
                let mut rows = results.to_vec();
                rows[row].effect = leak_slice(steps);
                with_rows(leak_slice(rows))
            });
            visit_child(step, &format!("{at}, row {row} step {i}"), &rebuild, out);
        }
    }
}

/// The neighbours of what each part of a [`CoinFlips`] does.
fn coin_flip_children(flips: CoinFlips, at: &str, out: &mut Vec<(String, Kind, String, Effect)>) {
    let rebuilt = |changed: CoinFlips| Effect::flip_coins(Box::leak(Box::new(changed)));
    let won: Rebuild = Rc::new(move |per_win| rebuilt(CoinFlips { per_win, ..flips }));
    visit_child(flips.per_win, &format!("{at}, flips won"), &won, out);
    let lost: Rebuild = Rc::new(move |per_lose| rebuilt(CoinFlips { per_lose, ..flips }));
    visit_child(flips.per_lose, &format!("{at}, flips lost"), &lost, out);
    if let Some((n, effect)) = flips.if_all_won {
        let all: Rebuild = Rc::new(move |effect| {
            rebuilt(CoinFlips {
                if_all_won: Some((n, effect)),
                ..flips
            })
        });
        visit_child(effect, &format!("{at}, all flips won"), &all, out);
    }
}

/// The neighbours of the node `effect` itself, at `at`, with its sites recorded. A node of the
/// instruction that `local` asks no neighbours for records a site with none ([`super::cover`]).
fn recorded(effect: &'static Effect, at: &str) -> Vec<(Kind, String, Effect)> {
    at_node(at, || {
        let since = super::recorded_count();
        let found = local(effect);
        if super::recording() {
            record(effect, &found);
            super::cover(since, own_nodes(effect));
        }
        found
    })
}

/// The `what` of each node the walk of `effect` meets that is no node of an instruction
/// [`effect_neighbours`] descends into: the nodes of the instruction itself.
fn own_nodes(effect: &'static Effect) -> Vec<String> {
    let mut nodes = Vec::new();
    effect.walk(&mut |node| nodes.push(super::node_what(node)));
    for child in children(effect) {
        child.walk(&mut |node| {
            let what = super::node_what(node);
            if let Some(i) = nodes.iter().position(|w| *w == what) {
                nodes.swap_remove(i);
            }
        });
    }
    nodes
}

/// The instructions [`effect_neighbours`] descends into from `effect`.
fn children(effect: &'static Effect) -> Vec<&'static Effect> {
    match *effect {
        Effect::Sequence(effects)
        | Effect::OneOf(effects)
        | Effect::Choice(
            ChoiceEffect::OneOfBy {
                effects,
                villainous: true,
                ..
            }
            | ChoiceEffect::CollectOptions { effects, .. }
            | ChoiceEffect::Joint(JointChoice::DistinctPlayers(effects)),
        ) => effects.iter().collect(),
        Effect::Throw(throw) => throw.hit.iter().collect(),
        Effect::Choice(ChoiceEffect::RollGroup(vellum_card::GroupRoll { then, .. })) => {
            then.iter().collect()
        }
        Effect::If {
            then, otherwise, ..
        } => std::iter::once(then).chain(otherwise).collect(),
        Effect::FirstWilling(_, accept, decline) => vec![accept, decline],
        Effect::FirstToPay { paid, unpaid, .. } => vec![paid, unpaid],
        Effect::May { effect, .. }
        | Effect::Unless { effect, .. }
        | Effect::UnlessAny { effect, .. }
        | Effect::EachMayPay {
            then_unpaid: effect,
            ..
        }
        | Effect::ForEachPlayer { effect, .. }
        | Effect::ForLinkedPlayer(effect)
        | Effect::OwnersPut(effect)
        | Effect::ForEachObject { effect, .. }
        | Effect::ForEachTarget { effect, .. }
        | Effect::ForEachColor(effect)
        | Effect::WithSavedCount(_, effect)
        | Effect::Choice(
            ChoiceEffect::Vote { then: effect, .. }
            | ChoiceEffect::SecretVote { then: effect, .. }
            | ChoiceEffect::VoteForCards { then: effect, .. }
            | ChoiceEffect::SecretVoteForPlayers { then: effect }
            | ChoiceEffect::SecretVoteForCreatures { then: effect, .. }
            | ChoiceEffect::ForEachVote { then: effect, .. }
            | ChoiceEffect::JoinMana { then: effect }
            | ChoiceEffect::ModifyInChosenOrder { then: effect, .. }
            | ChoiceEffect::WithOpponent { then: effect, .. },
        )
        | Effect::ReplaceNextDraw {
            instead: effect, ..
        }
        | Effect::ExileUntil {
            when_found: effect, ..
        }
        | Effect::Discover {
            then: Some(effect), ..
        } => vec![effect],
        Effect::Repeat { body, stop, .. } => std::iter::once(body).chain(stop.action()).collect(),
        Effect::RollDie(vellum_card::Roll {
            zero_or_less,
            results,
            ..
        }) => zero_or_less
            .iter()
            .chain(results.iter().flat_map(|result| result.effect))
            .collect(),
        Effect::Choice(ChoiceEffect::ResultTable(results)) => {
            results.iter().flat_map(|row| row.effect).collect()
        }
        Effect::Choice(ChoiceEffect::FlipCoinsRange(flips)) => flips.outcomes().to_vec(),
        Effect::Choice(ChoiceEffect::FlipPair {
            both_heads,
            both_tails,
        }) => vec![both_heads, both_tails],
        Effect::Choice(ChoiceEffect::AssignPair { first, other }) => vec![first, other],
        Effect::Choice(ChoiceEffect::FlipForOpponents { won, lost }) => vec![won, lost],
        Effect::Choice(ChoiceEffect::FlipUntilLossOrStop { rewards }) => rewards.to_vec(),
        Effect::Choice(choice) if let Some(outcomes) = choice.after_reveal() => outcomes.to_vec(),
        Effect::Choice(ChoiceEffect::Joint(JointChoice::OfferEach {
            action,
            per_acceptance,
            ..
        })) => vec![action, per_acceptance],
        _ => Vec::new(),
    }
}

/// "The next time you would lose the game this turn, instead [instead]".
pub(crate) fn instead_of_loss(instead: &'static Effect) -> Effect {
    Effect::Keyword(leak(vellum_card::KeywordEffect::NextTime(
        vellum_card::NextTime::LoseGame { instead },
    )))
}

/// Records the instruction's own sites, including any condition or counter kind.
fn record(effect: &Effect, neighbours: &[(Kind, String, Effect)]) {
    // A replacement that fails in its enclosing ability never reaches a game table.
    let valid = |(_, _, changed): &(Kind, String, Effect)| accepted(*changed);
    let found = usize::from(neighbours.iter().any(valid));
    match *effect {
        // An empty sequence ([`Effect::NOTHING`]) is the body of an ability that does nothing
        // as it resolves, such as a static ability's, and no instruction.
        Effect::Sequence([]) => {}
        Effect::Keyword(keyword) => noted("KeywordEffect", keyword, found),
        _ => noted("Effect", effect, found),
    }
    // A changed amount or player says nothing about the condition of the same instruction.
    let condition = match effect {
        Effect::If { condition, .. }
        | Effect::Reflexive {
            condition: Some(condition),
            ..
        } => Some(condition),
        Effect::Repeat { stop, .. } => stop.condition(),
        _ => effect.operands().condition,
    };
    if let Some(condition) = condition {
        let changed = neighbours
            .iter()
            .any(|n| n.0 == Kind::EffectCondition && valid(n));
        noted("Condition", condition, usize::from(changed));
    }
    // Instructions with a `CounterKind` field ask for its neighbours directly in `local`.
    // Remaining instructions fix their counter kind by rule (such as fabricate or adapt).
    if let Some(kind) = effect.placed_counter()
        && !matches!(
            effect,
            Effect::AddCounters { .. }
                | Effect::AddPlayerCounters { .. }
                | Effect::DistributeCounters { .. }
                | Effect::DistributeCountersBy { .. }
                | Effect::MoveCounter { .. }
                | Effect::MoveOneOfEachMissingCounter { .. }
                | Effect::MoveSomeCounters { .. }
                | Effect::PutCountersOf { .. }
                | Effect::AddCountersToBoth { .. }
                | Effect::AddCountersUpTo { .. }
                | Effect::EntersWithAdditional { .. }
                | Effect::ReturnTransformed { .. }
        )
    {
        operands::fixed_counter(kind);
    }
}
