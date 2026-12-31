//! Trigger-matching arms split from [`super::fires`] for the non-zone, non-combat event kinds.
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use vellum_card::{Node, Span};
use vellum_kernel::Number as _;
use vellum_kernel::listener::ClassifiedTrigger;

use super::super::subject::MatchSubject;
use super::super::{acts, cast_number, counters};
use crate::card::{Subject, Trigger, Words};
use crate::filter::{Evaluate as _, is_for};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::damage::accepts_object;
use crate::replacement::event::MatchedEvent;
use crate::state::{AbilityRef, Count, ObjectRef, State, TriggerInfo, TriggeredAbility};
use crate::table::GameTable;

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn fires_other<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: &mut AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
    classified: ClassifiedTrigger,
    subject: &MatchSubject<'_, L>,
    you: Seat,
    whose: &dyn Fn(Seat) -> bool,
    words: &dyn Fn() -> Words,
) -> Result<Option<TriggerInfo<L>>, Full> {
    let this = of.source.map(|r| r.slot);
    let info = |object: Option<ObjectRef<L>>, player: Seat, amount: L::Count| {
        TriggerInfo::new(object, player, amount)
    };
    Ok(match *e {
        MatchedEvent::Crime { player } => {
            let ClassifiedTrigger::Crime = classified else {
                return Ok(None);
            };
            whose(player).then(|| info(None, player, L::Count::ZERO))
        }
        // The player the Ring tempted, and the creature they chose as their Ring-bearer. With no
        // creature to choose, the Ring still tempted them (see CR 701.54d), but they chose none.
        MatchedEvent::RingTempted { player, bearer } => {
            let (ClassifiedTrigger::RingTempted | ClassifiedTrigger::RingBearerChosen) = classified
            else {
                return Ok(None);
            };
            let happened = bearer.is_some() || matches!(classified, ClassifiedTrigger::RingTempted);
            (happened && whose(player)).then(|| info(bearer, player, L::Count::ZERO))
        }
        MatchedEvent::DieRolled {
            player,
            sides,
            result,
            natural,
            source,
            leads,
        } => {
            // See CR 706.2: "After considering all applicable modifiers, the final number is the
            // result of the die roll." Each die kept is heard by itself.
            let heard = leads && matches!(classified, ClassifiedTrigger::RolledDice)
                || matches!(classified, ClassifiedTrigger::RolledNatural(n) if n == natural)
                || natural == sides && matches!(classified, ClassifiedTrigger::NaturalMaximum)
                || matches!(classified, ClassifiedTrigger::RolledAtLeast(n) if result >= n.into());
            // These read the result with its sign (`Amount::DieResult`). The die is counted before
            // it is matched (`actions::dice`), so the count is its own number in the turn.
            let nth = |n: u8| {
                let count = s.counted(t, Count::DiceRolled, Span::ThisTurn, player);
                count.to_i64() == n.into()
            };
            let signed = matches!(classified, ClassifiedTrigger::RollsDie)
                || matches!(classified, ClassifiedTrigger::RolledValue(n) if result == n.into())
                || matches!(
                    classified,
                    ClassifiedTrigger::RolledDieInRange { min, max } if (min..=max).contains(&result)
                )
                || matches!(classified, ClassifiedTrigger::RolledNthDie(n) if nth(n));
            if signed && whose(player) {
                return TriggerInfo::of_die(source, player, read_result(t, of, result)).map(Some);
            }
            if !(heard && whose(player)) {
                return Ok(None);
            }
            let amount = L::Count::try_from_i64(result.max(0)).ok_or_else(Full::here)?;
            Some(info(source, player, amount))
        }
        // Once for all the dice one instruction had a player roll (see CR 603.2c).
        MatchedEvent::DiceKept { player, total } => {
            let ClassifiedTrigger::DiceKept = classified else {
                return Ok(None);
            };
            whose(player).then(|| info(None, player, total))
        }
        // Once for each flip won or lost (see CR 705.2).
        MatchedEvent::CoinFlip {
            player: p,
            won: w,
            source: s,
        } => (classified.hears_flip(w) && whose(p)).then(|| info(Some(s), p, L::Count::ONE)),
        // A spell cast or a copy put on the stack (see CR 707.10), controlled by its copier.
        // A copy isn't cast (see CR 707.10), so it has no number among the casts.
        MatchedEvent::Copied {
            spell,
            controller,
            cast,
            ..
        } => {
            // "Whenever you copy a spell" hears the copies alone.
            if !matches!(classified, ClassifiedTrigger::CastOrCopy)
                && (cast || !matches!(classified, ClassifiedTrigger::Copy))
            {
                return Ok(None);
            }
            (whose(controller)
                && subject.matches(spell, words)
                && (!cast || cast_number::matches(s, t, controller, trigger)))
            .then(|| info(Some(spell), controller, L::Count::ZERO))
        }
        // A played land or cast spell (see CR 701.18b). A copy of a card is "then cast"
        // (see CR 707.12) using a token object, and "a token isn't a card" (see CR 111.6).
        MatchedEvent::Played {
            object,
            player,
            from,
        } => {
            let ClassifiedTrigger::PlaysFrom { zones, cards_only } = classified else {
                return Ok(None);
            };
            let player = player.unwrap_or_else(|| s.controller(object.slot));
            (whose(player)
                && (!cards_only || !s.object(object.slot).is_token())
                && cast_number::played_from(s, zones, from, object, player)
                && subject.matches(object, words))
            .then(|| info(Some(object), player, L::Count::ZERO))
        }
        // A player who gains 0 life has no life gain event (see CR 119.9).
        MatchedEvent::LifeGained {
            player,
            amount,
            spell,
            ..
        } => {
            if !whose(player) || amount <= L::Life::ZERO {
                return Ok(None);
            }
            // The spell is read as it is now, even one that has left the stack as it resolves.
            let caused = if let ClassifiedTrigger::LifeGainedFromSpell(filter) = classified {
                spell.is_some_and(|spell| filter.matches(s, t, spell.slot, you, &words()))
            } else {
                matches!(classified, ClassifiedTrigger::LifeGained)
            };
            if !caused {
                return Ok(None);
            }
            // More life than the trigger's amount holds continues the game in `Large`.
            let amount = amount.to_layout::<L::Count>().ok_or_else(Full::here)?;
            Some(info(None, player, amount))
        }
        // Once for all the counters a player got at one time (see CR 603.2c).
        MatchedEvent::CountersGotten {
            player,
            kind,
            amount,
        } => {
            let ClassifiedTrigger::CountersGotten(wanted) = classified else {
                return Ok(None);
            };
            (wanted == kind && whose(player)).then(|| info(None, player, amount))
        }
        // A player who loses 0 life has no life loss event, as one who gains 0 has no life gain
        // event (see CR 119.9).
        MatchedEvent::LifeLost { player, amount } => {
            let ClassifiedTrigger::LifeLost = classified else {
                return Ok(None);
            };
            if !whose(player) || amount <= L::Life::ZERO {
                return Ok(None);
            }
            // More life than the trigger's amount holds continues the game in `Large`.
            let amount = amount.to_layout::<L::Count>().ok_or_else(Full::here)?;
            Some(info(None, player, amount))
        }
        // One of the players that the trigger is about together, so it names none of them.
        MatchedEvent::LifeLostExactly { player, amount } => {
            if let ClassifiedTrigger::LifeLostExactly(n) = classified {
                (whose(player) && amount.to_i64() == i64::from(n))
                    .then(|| info(None, you, L::Count::from(n)))
            } else if let ClassifiedTrigger::OpponentsLostLifeTogether = classified {
                (whose(player) && amount > L::Life::ZERO).then(|| info(None, you, L::Count::ZERO))
            } else {
                return Ok(None);
            }
        }
        // Once for each player who lost the life (see CR 603.2c).
        MatchedEvent::LifeLostToEffect { player, amount, by } => {
            let ClassifiedTrigger::LifeLostToEffect {
                by: whose_effect,
                n,
            } = classified
            else {
                return Ok(None);
            };
            (whose(player) && is_for(&whose_effect, by, you) && amount.to_i64() == i64::from(n))
                .then(|| info(None, player, L::Count::from(n)))
        }
        // Once for each player and effect, for all that it prevented at one time (see CR 615.13).
        MatchedEvent::DamagePrevented { player, amount } => {
            let ClassifiedTrigger::DamagePrevented(players) = classified else {
                return Ok(None);
            };
            is_for(&players, player, you).then(|| info(None, player, amount))
        }
        // "The chosen player" is the one this permanent remembers choosing.
        MatchedEvent::PlayerLost { player } => {
            let ClassifiedTrigger::PlayerLost = classified else {
                return Ok(None);
            };
            let lost = if trigger.whose == vellum_card::Players::Chosen {
                this.and_then(|slot| s.chosen_player(slot)) == Some(player)
            } else {
                whose(player)
            };
            lost.then(|| info(None, player, L::Count::ZERO))
        }
        MatchedEvent::CountersPut {
            object,
            kind,
            count,
            by,
        } => {
            let placed = (object, kind, count, by);
            if let ClassifiedTrigger::CounterThreshold { kind, threshold } = classified {
                let info = counters::reached(subject, (kind, threshold), placed, whose, words);
                return Ok(info);
            }
            let wanted = if let ClassifiedTrigger::CountersPut(wanted) = classified {
                wanted
            } else if let ClassifiedTrigger::CountersPutAnywhere = classified {
                None
            } else {
                return Ok(None);
            };
            let info = counters::put(subject, wanted, placed, whose, words);
            // One of the permanents that the trigger is about together, so it names none of them.
            if counters::on_any(trigger) {
                return Ok(info.map(|info| TriggerInfo {
                    object: None,
                    ..info
                }));
            }
            info
        }
        // "On a permanent or player": here a player.
        MatchedEvent::CountersPutOnPlayer { player, count, by } => {
            let ClassifiedTrigger::CountersPutAnywhere = classified else {
                return Ok(None);
            };
            whose(by).then(|| info(None, player, count))
        }
        MatchedEvent::Acted {
            act,
            player,
            by,
            object,
            before,
            after,
            amount,
        } => acts::acted(
            subject,
            &classified,
            (act, player, by, object),
            (before, after, amount),
            whose(player),
            words,
        )
        .map(|fired| acts::counting_removed(t, of, (act, amount), fired)),
        MatchedEvent::PhasesIn { object } => {
            let ClassifiedTrigger::PhasesIn = classified else {
                return Ok(None);
            };
            subject
                .matches(object, words)
                .then(|| info(Some(object), you, L::Count::ZERO))
        }
        // The ability names none of them. One on a permanent that phases out with them triggers
        // too (see CR 603.10b): "Abilities that trigger when a permanent phases out look back in
        // time." The ruling of The War Doctor that says otherwise (October 13, 2023) is wrong.
        MatchedEvent::PhasesOut { permanents } => {
            let ClassifiedTrigger::PhasesOut = classified else {
                return Ok(None);
            };
            let words = words();
            let state = subject.state;
            permanents
                .any(|slot| subject.matches(state.object_ref(slot), || words))
                .then(|| info(None, you, L::Count::ZERO))
        }
        MatchedEvent::BecomesRenowned { object } => {
            let ClassifiedTrigger::BecomesRenowned = classified else {
                return Ok(None);
            };
            subject
                .matches(object, words)
                .then(|| info(Some(object), you, L::Count::ZERO))
        }
        MatchedEvent::Fights { object } => {
            let ClassifiedTrigger::Fights = classified else {
                return Ok(None);
            };
            // "One or more" are matched together (`super::together::match_together`).
            (!trigger.batched && subject.matches(object, words))
                .then(|| info(Some(object), you, L::Count::ZERO))
        }
        MatchedEvent::MillsBatch { player } => {
            let ClassifiedTrigger::MillsBatch = classified else {
                return Ok(None);
            };
            // One that names some cards is matched with the cards (`super::milled`).
            (!trigger.is_of_some_cards_milled() && whose(player))
                .then(|| info(None, player, L::Count::ZERO))
        }
        MatchedEvent::VotingFinished { votes } => {
            matches!(classified, ClassifiedTrigger::VotingFinished)
                .then(|| TriggerInfo::of_group(votes))
        }
        MatchedEvent::OpenedAttraction { object, player } => {
            let ClassifiedTrigger::OpenedAttraction = classified else {
                return Ok(None);
            };
            (whose(player) && subject.matches(object, words))
                .then(|| info(Some(object), player, L::Count::ZERO))
        }
        MatchedEvent::Visited {
            object,
            player,
            result,
        } => {
            let ClassifiedTrigger::Visited = classified else {
                return Ok(None);
            };
            (whose(player) && subject.matches(object, words))
                .then(|| info(Some(object), player, result.into()))
        }
        MatchedEvent::VisitRoll { player, result } => {
            let ClassifiedTrigger::VisitRoll = classified else {
                return Ok(None);
            };
            whose(player).then(|| info(None, player, result))
        }
        MatchedEvent::ClaimedPrize { object, player } => {
            let ClassifiedTrigger::ClaimedPrize = classified else {
                return Ok(None);
            };
            (whose(player) && subject.matches(object, words))
                .then(|| info(Some(object), player, L::Count::ZERO))
        }
        MatchedEvent::FinalSagaChapter { saga, controller } => {
            let ClassifiedTrigger::FinalSagaChapter = classified else {
                return Ok(None);
            };
            whose(controller).then(|| info(Some(saga), controller, L::Count::ZERO))
        }
        // The cycled card where it now is, the cycler, and the X paid in the cycling cost (see
        // CR 702.29c). "This card" is the card's own ability, found where the card went.
        MatchedEvent::Cycled { player, card, x } => {
            let ClassifiedTrigger::Cycled = classified else {
                return Ok(None);
            };
            (whose(player) && subject.matches(card, words)).then(|| info(Some(card), player, x))
        }
        // The permanent tapped for mana and the player who activated the {T} mana ability
        // (see CR 106.12a).
        MatchedEvent::TappedForMana {
            object,
            player,
            kinds,
        } => {
            let ClassifiedTrigger::TappedForMana = classified else {
                return Ok(None);
            };
            // A land that its own mana ability sacrificed is read as it last was (see CR 608.2h).
            let tapped = || {
                if let Subject::A(filter) = trigger.subject
                    && !s.is_current(object)
                {
                    accepts_object(s, t, filter, object, you, &words(), 0)
                } else {
                    subject.matches(object, words)
                }
            };
            (whose(player) && tapped())
                .then(|| info(Some(object), player, read_kinds(t, of, kinds)))
        }
        // The permanent, and how much mana its ability produced.
        MatchedEvent::ManaAbilityResolved { object, amount } => {
            let ClassifiedTrigger::ManaAbilityResolved = classified else {
                return Ok(None);
            };
            (subject.matches(object, words)).then(|| info(Some(object), you, amount))
        }
        // The permanent and the player who gained control of it, from a player the trigger
        // names. "That Equipment" of a delayed trigger is the one it carries, which the store
        // of delayed triggers compared.
        MatchedEvent::ControlChanged { object, from, to } => {
            let ClassifiedTrigger::ControlChanged { from: losing } = classified else {
                return Ok(None);
            };
            let about = matches!(trigger.subject, vellum_card::Subject::Carried(_))
                || subject.matches(object, words);
            (whose(to) && is_for(&losing, from, you) && about)
                .then(|| info(Some(object), to, L::Count::ZERO))
        }
        MatchedEvent::Enters { .. }
        | MatchedEvent::Attack { .. }
        | MatchedEvent::Block { .. }
        | MatchedEvent::Damage { .. }
        | MatchedEvent::Step { .. }
        | MatchedEvent::Tokens { .. }
        | MatchedEvent::Cast { .. }
        | MatchedEvent::Discard { .. }
        | MatchedEvent::DiscardedByOpponent { .. }
        | MatchedEvent::DiscardBatch { .. }
        | MatchedEvent::PutIntoGraveyard { .. }
        | MatchedEvent::LeavesGraveyard { .. }
        | MatchedEvent::Draw { .. }
        | MatchedEvent::Targeted { .. }
        | MatchedEvent::PlayerTargeted { .. }
        | MatchedEvent::PutOntoStack { .. }
        | MatchedEvent::TargetsChosen { .. }
        | MatchedEvent::Mutated { .. }
        | MatchedEvent::TurnedFaceUp { .. }
        | MatchedEvent::Transformed { .. }
        | MatchedEvent::DoorUnlocked { .. }
        | MatchedEvent::ClassLevel { .. }
        | MatchedEvent::BecomesMonstrous { .. }
        | MatchedEvent::DesignationTaken { .. }
        | MatchedEvent::CombatDamageBatch { .. }
        | MatchedEvent::CombatDamageToPlayersTogether { .. }
        | MatchedEvent::Blocked { .. }
        | MatchedEvent::Unblocked { .. }
        | MatchedEvent::CountersRemoved { .. }
        | MatchedEvent::DealtDamage { .. }
        | MatchedEvent::Tapped { .. }
        | MatchedEvent::Untapped { .. }
        | MatchedEvent::DealtTotal { .. }
        | MatchedEvent::Attachment { .. }
        | MatchedEvent::TappedTogether { .. }
        | MatchedEvent::ExcessDamage { .. }
        | MatchedEvent::UntappedInStep { .. }
        | MatchedEvent::BecomesPlotted { .. } => unreachable!("handled by fires"),
    })
}

/// The `kinds` of mana a tapped permanent produced, for an ability that reads them. Another keeps
/// none, so that two of its triggers that differ only in them stay interchangeable.
#[cold]
#[inline(never)]
fn read_kinds<L: Layout>(
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    kinds: u8,
) -> L::Count {
    let mut reads = false;
    super::super::ability(t, of).walk(&mut |node| {
        reads |= matches!(
            node,
            Node::Condition(vellum_card::Condition::SharesProducedColor(_))
        );
    });
    L::Count::from(if reads { kinds } else { 0 })
}

/// The `result` of a die, for an ability that reads it ([`vellum_card::Amount::DieResult`]). Another
/// keeps 0, so that two of its triggers that differ only in the result stay interchangeable.
#[cold]
#[inline(never)]
fn read_result<L: Layout>(t: &GameTable, of: &AbilityRef<L, TriggeredAbility>, result: i64) -> i64 {
    let mut reads = false;
    super::super::ability(t, of).walk(&mut |node| {
        reads |= matches!(
            node,
            Node::Amount(vellum_card::Amount::DieResult)
                | Node::Condition(vellum_card::Condition::RolledAtLeast(_))
        );
    });
    if reads { result } else { 0 }
}
