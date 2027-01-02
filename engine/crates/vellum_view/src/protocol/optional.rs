//! What the "you may" of a resolving ability offers, for its question to say.
//!
//! The record of a [`Purpose::May`](vellum_engine::card::Purpose::May) does not carry which
//! effect asks, so the question is worded only where the ability has a single "may".

use vellum_card::{
    Ability, Amount, AnteEffect, Arrival, Behavior, CounterEffect, Effect, Governed, KeywordEffect,
    Objects, PlayerRules, Players, StackEffect, TriggerEvent,
};
use vellum_card_text::{render_counters, render_created_tokens, render_upkeep_action};
use vellum_engine::layout::Queue;
use vellum_engine::state::StackEntry;
use vellum_engine::{GameTable, Layout, Observation};

use crate::prompt::wording::Does;

/// A required target on the battlefield can change before resolution. The player
/// chooses it for the stack and decides whether to return it only as the trigger resolves.
pub(crate) fn returns_permanent(ability: &Ability) -> bool {
    matches!(
        ability.declined_at_targets(),
        Some(Effect::ReturnToHand(Objects::Target(_)))
    ) && ability.targets()[0].kind == vellum_card::TargetKind::Permanent
}

/// The things the optional effect of `entry` creates or puts: "a Treasure token", "a +1/+1
/// counter".
pub(super) fn words<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    entry: &StackEntry<L>,
) -> Option<String> {
    let ability = entry.ability_in(t)?;
    if asks_upkeep_action(ability) {
        let words = obs.shown().entry_words(entry);
        return render_upkeep_action(t.def(entry.card()), entry.face(), ability, &words);
    }
    if returns_permanent(ability) {
        let target = entry.targets.as_slice().first()?.as_object()?;
        return super::name(t, obs, target.slot).map(str::to_owned);
    }
    match *only_optional_effect(ability)? {
        Effect::CreateTokens {
            token,
            count,
            arrival,
            ..
        } => Some(render_created_tokens(
            token,
            count,
            arrival,
            &obs.shown().entry_words(entry),
        )),
        Effect::Keyword(&KeywordEffect::Investigate { count, token, .. }) => {
            Some(render_created_tokens(
                token,
                Amount::Fixed(count),
                Arrival::NONE,
                &obs.shown().entry_words(entry),
            ))
        }
        Effect::AddCounters {
            objects: Objects::This,
            kind,
            count: Amount::Fixed(count),
        }
        | Effect::Counters(CounterEffect::AddCountersBy {
            objects: Objects::This,
            kind,
            count,
            ..
        }) => Some(render_counters(kind, count)),
        _ => None,
    }
}

/// Cumulative upkeep whose cost is an action, which is asked about in that action's words.
fn asks_upkeep_action(ability: &Ability) -> bool {
    matches!(
        ability.body(),
        Behavior::Data(Effect::Keyword(KeywordEffect::CumulativeUpkeepAction(_)))
    )
}

/// What the optional effect of `ability` does, where its question is worded after it.
pub(super) fn does(ability: &Ability) -> Option<Does> {
    if asks_upkeep_action(ability) {
        return Some(Does::UpkeepAction);
    }
    if let Behavior::Data(Effect::OnStack(StackEffect::CounterThenMayCopy { .. })) = ability.body()
    {
        return Some(Does::CopyThatSpell);
    }
    if returns_permanent(ability) {
        return Some(Does::ReturnPermanent);
    }
    if offers_ante(ability) {
        return Some(Does::AnteTopCard);
    }
    match *only_optional_effect(ability)? {
        Effect::Keyword(&KeywordEffect::Convert(_)) => Some(Does::Convert),
        Effect::AddCounters {
            objects: Objects::This,
            count: Amount::Fixed(_),
            ..
        }
        | Effect::Counters(
            CounterEffect::AddCounterKinds {
                objects: Objects::This,
                ..
            }
            | CounterEffect::AddCountersBy {
                objects: Objects::This,
                ..
            },
        ) => Some(Does::PutCountersOnIt),
        ref effect if copies_one_spell(effect) && triggers_on_a_spell(ability) => {
            Some(Does::CopyThatSpell)
        }
        Effect::ChangeRule { rule, .. }
            if rule.players == Players::DefendingPlayer
                && matches!(rule.what, Governed::Player(PlayerRules::HAND_REVEALED)) =>
        {
            Some(Does::RevealDefendersHand)
        }
        // Ripple's question. One card is asked about under the name of the card that asks.
        Effect::Reveal(Objects::LibraryTop {
            players: Players::You,
            count: &Amount::Fixed(n @ 2..),
        }) => Some(Does::RevealTop(n)),
        _ => None,
    }
}

/// Whether every "may" of `ability` offers to ante the top card of a library, which is the
/// asked player's own, since only its owner can ante a card (see CR 407.4). A "may" that each
/// player is asked in turn is among them.
fn offers_ante(ability: &Ability) -> bool {
    let Behavior::Data(effect) = ability.body() else {
        return false;
    };
    let antes = |e: &Effect| {
        matches!(*e, Effect::May { effect, .. } if matches!(
            *effect,
            Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::Ante(Objects::LibraryTop {
                count: &Amount::Fixed(1),
                ..
            })))
        ))
    };
    effect.any(&antes) && !effect.any(&|e| matches!(e, Effect::May { .. }) && !antes(e))
}

/// Whether `ability` has a player choose an object and next has a permanent become a copy of it,
/// so that the choice says what it is for.
pub(super) fn copies_chosen(ability: &Ability) -> bool {
    let Behavior::Data(Effect::Sequence(effects)) = ability.body() else {
        return false;
    };
    effects.windows(2).any(|pair| {
        matches!(
            pair,
            [
                Effect::Choose { .. },
                Effect::BecomeCopy {
                    of: Objects::Those,
                    ..
                }
            ]
        )
    })
}

/// The effect of the only "may" in `ability`, if it has just one and that one is a whole
/// instruction of the ability rather than part of another.
fn only_optional_effect(ability: &Ability) -> Option<&'static Effect> {
    let Behavior::Data(effect) = ability.body() else {
        return None;
    };
    let effects = match effect {
        Effect::Sequence(effects) => *effects,
        effect => std::slice::from_ref(effect),
    };
    let asks = |effect: &Effect| effect.any(&|e| matches!(e, Effect::May { .. }));
    let mut optional = None;
    for effect in effects {
        if let Effect::May { effect, .. } = *effect
            && !asks(effect)
            && optional.is_none()
        {
            optional = Some(effect);
        } else if asks(effect) {
            return None;
        }
    }
    optional
}

/// Whether `effect` makes one copy of what its ability triggered on, and does nothing else but
/// change that copy ("If the copy is a permanent spell, it gains haste").
fn copies_one_spell(effect: &Effect) -> bool {
    let (first, rest) = match effect {
        Effect::Sequence([first, rest @ ..]) => (first, rest),
        effect => (effect, &[][..]),
    };
    let copies = matches!(
        first,
        Effect::CopySpell {
            spells: Objects::TriggeredOn,
            count: Amount::Fixed(1),
            ..
        }
    );
    let does_more = |effect: &Effect| {
        effect.any(&|e| {
            !matches!(
                e,
                Effect::Sequence(_) | Effect::If { .. } | Effect::Modify { .. }
            )
        })
    };
    copies && !rest.iter().any(does_more)
}

/// Whether what `ability` triggers on is always a spell, and never a land or an ability.
fn triggers_on_a_spell(ability: &Ability) -> bool {
    ability.trigger().is_some_and(|trigger| {
        trigger.event.is_cast()
            || matches!(
                trigger.event,
                TriggerEvent::CastsOrCopies | TriggerEvent::Copies
            )
    })
}
