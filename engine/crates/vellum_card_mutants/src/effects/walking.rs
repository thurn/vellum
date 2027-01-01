//! The instructions that each instruction holds, and the record of those a card changes.

use super::{
    ChoiceEffect, CoinFlips, DieResult, Effect, JointChoice, Kind, Rc, Rebuild, accepted, at_node,
    checking, effect_neighbours, leak, leak_slice, local, nested, noted, operands,
};
use vellum_card::CounterEffect;

pub(super) fn branches(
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

pub(super) fn visit_child(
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

pub(super) fn roll_die_children(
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
pub(super) fn row_children(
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
pub(super) fn coin_flip_children(
    flips: CoinFlips,
    at: &str,
    out: &mut Vec<(String, Kind, String, Effect)>,
) {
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
/// instruction that `local` asks no neighbours for records a site with none ([`crate::cover`]).
pub(super) fn recorded(effect: &'static Effect, at: &str) -> Vec<(Kind, String, Effect)> {
    at_node(at, || {
        let since = crate::recorded_count();
        let found = local(effect);
        if crate::recording() {
            record(effect, &found);
            crate::cover(since, own_nodes(effect));
        }
        found
    })
}

/// The `what` of each node the walk of `effect` meets that is no node of an instruction
/// [`effect_neighbours`] descends into: the nodes of the instruction itself.
pub(super) fn own_nodes(effect: &'static Effect) -> Vec<String> {
    let mut nodes = Vec::new();
    effect.walk(&mut |node| nodes.push(crate::node_what(node)));
    for child in children(effect) {
        child.walk(&mut |node| {
            let what = crate::node_what(node);
            if let Some(i) = nodes.iter().position(|w| *w == what) {
                nodes.swap_remove(i);
            }
        });
    }
    nodes
}

/// The instructions [`effect_neighbours`] descends into from `effect`.
pub(super) fn children(effect: &'static Effect) -> Vec<&'static Effect> {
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
            | ChoiceEffect::WithOpponent { then: effect, .. }
            | ChoiceEffect::UnlessSacrifices {
                otherwise: effect, ..
            }
            | ChoiceEffect::ControllersMayHaveYouDraw {
                otherwise: effect, ..
            },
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
        Effect::Choice(ChoiceEffect::ClaimPrize(prize)) => vec![prize],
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
pub(super) fn record(effect: &Effect, neighbours: &[(Kind, String, Effect)]) {
    // A replacement that fails in its enclosing ability never reaches a game table.
    let valid = |(_, _, changed): &(Kind, String, Effect)| accepted(*changed);
    let found = usize::from(neighbours.iter().any(valid));
    match *effect {
        // An empty sequence ([`Effect::NOTHING`]) is the body of an ability that does nothing
        // as it resolves, such as a static ability's, and no instruction.
        Effect::Sequence([]) => {}
        Effect::Keyword(keyword) => noted("KeywordEffect", &keyword.named(), found),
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
                | Effect::Counters(
                    CounterEffect::DistributeCounters { .. }
                        | CounterEffect::DistributeCountersBy { .. }
                        | CounterEffect::MoveCounter { .. }
                        | CounterEffect::MoveOneOfEachMissingCounter { .. }
                        | CounterEffect::MoveSomeCounters { .. }
                        | CounterEffect::PutCountersOf { .. }
                        | CounterEffect::AddCountersToBoth { .. }
                        | CounterEffect::AddCountersBy { .. }
                        | CounterEffect::AddCountersUpTo { .. }
                        | CounterEffect::EntersWithAdditional { .. }
                )
                | Effect::ReturnTransformed { .. }
        )
    {
        operands::fixed_counter(kind);
    }
}
