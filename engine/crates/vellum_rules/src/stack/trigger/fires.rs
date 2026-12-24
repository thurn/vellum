//! Whether one triggered ability fires on one classified event, and with what object, player
//! and amount ([`fires`]).
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use vellum_kernel::Number as _;
use vellum_kernel::listener::{CastTrigger, ClassifiedTrigger, EntersTrigger, TargetedTrigger};

use super::entered::entered_amount;
use super::subject::MatchSubject;
use super::{attack, begins, blocked, cast_number, counters, damage, doors, graveyard};
use crate::card::{Act, CastingKinds, Castings, Trigger, Words};
use crate::filter::is_for;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{MatchedEvent, Reason};
use crate::state::TriggeredAbility;
use crate::state::{AbilityRef, ObjectRef, State, TriggerInfo, Zone};
use crate::table::{Capability, GameTable};

/// Whether a trigger of a source controlled by `you` fires on `e`, an event of the kind it
/// listens to, and with what: the event's object if it is the trigger's subject, the
/// event's player if the trigger is for them, and an amount. A trigger of the spell being
/// cast also keeps its source's paid costs in `of`.
///
/// Each kind of event says what it is about, and the subject and the players are read the
/// same way for every one ([`MatchSubject`], [`is_for`]). The card table has refused
/// every trigger this would not match ([`vellum_kernel::listener::listens_to`]).
#[allow(clippy::too_many_lines)]
pub(super) fn fires<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: &mut AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
) -> Result<Option<TriggerInfo<L>>, Full> {
    let classified = match ClassifiedTrigger::classify(trigger.event) {
        Ok(ClassifiedTrigger::Discard) if trigger.batched => ClassifiedTrigger::DiscardBatch,
        Ok(classified) => classified,
        Err(_) => return Ok(None),
    };
    // An "enters or transforms into" ability is indexed under entries and also matched
    // against a transform.
    debug_assert!(
        classified.kind() == e.kind()
            || matches!(
                (classified, e),
                (
                    ClassifiedTrigger::Enters(EntersTrigger::EntersOrTransforms),
                    MatchedEvent::Transformed { .. }
                )
            )
    );
    let this = of.source.map(|r| r.slot);
    let you = of.controller.seat();
    let info = |object: Option<ObjectRef<L>>, player: Seat, amount: L::Count| {
        TriggerInfo::new(object, player, amount)
    };
    let whose = |player: Seat| is_for(&trigger.whose, player, you);
    let words = || words.unwrap_or_else(|| this.map_or(Words::NONE, |slot| s.words_of(slot)));
    let subject = MatchSubject {
        state: s,
        table: t,
        subject: &trigger.subject,
        source: this,
        controller: you,
    };
    Ok(match *e {
        MatchedEvent::ClassLevel { object, level } => {
            let ClassifiedTrigger::ClassLevel(wanted) = classified else {
                return Ok(None);
            };
            (wanted == level && subject.matches(object, words))
                .then(|| info(Some(object), you, level.into()))
        }
        // The amount is the monstrosity's N, the X of the ability (see CR 701.37c).
        MatchedEvent::BecomesMonstrous { object, count } => {
            let ClassifiedTrigger::BecomesMonstrous = classified else {
                return Ok(None);
            };
            subject
                .matches(object, words)
                .then(|| info(Some(object), you, count))
        }
        MatchedEvent::Enters {
            object,
            reason,
            from,
            ..
        } => {
            let ClassifiedTrigger::Enters(kind) = classified else {
                return Ok(None);
            };
            // A "one or more" ability triggers once for all that entered together, not for each
            // (`super::zone_batch::match_batched_entering`).
            if trigger.batched {
                return Ok(None);
            }
            match kind {
                // A land played (see CR 305.1), never one put onto the battlefield (see CR 305.4).
                EntersTrigger::PlaysLand => {
                    let player = s.controller(object.slot);
                    (reason == Reason::Play && whose(player) && subject.matches(object, words))
                        .then(|| info(Some(object), player, L::Count::ZERO))
                }
                // CR 603.6a: "Each time an event puts one or more permanents onto the
                // battlefield, all permanents on the battlefield ... are checked for any
                // enters-the-battlefield triggers that match the event." A spell cast
                // from exile enters from the stack.
                EntersTrigger::EntersFrom(zone) if from != zone => None,
                // The amount is the X its spell was cast with
                // ([CR 107.3m](https://yawgatog.com/resources/magic-rules/#R1073m)): "If an object's
                // enters-the-battlefield triggered ability ... refers to X, and the spell that became
                // that object as it resolved had a value of X chosen for any of its costs, the value
                // of X for that ability is the same as the value of X for that spell".
                EntersTrigger::Enters
                | EntersTrigger::EntersFrom(_)
                | EntersTrigger::EntersOrTransforms => subject
                    .matches(object, words)
                    .then(|| info(Some(object), you, entered_amount(s, t, of, object))),
                // Triggers are matched as the move finishes, before anything else can tap or untap
                // the permanent, so whether it is tapped now is whether it entered tapped (CR 603.2).
                EntersTrigger::EntersUntapped => (!s.object(object.slot).is_tapped()
                    && subject.matches(object, words))
                .then(|| info(Some(object), you, s.x_of(object.slot))),
            }
        }
        MatchedEvent::Attack { player, attackers } => {
            let ClassifiedTrigger::Attack(kind) = classified else {
                return Ok(None);
            };
            attack::attack_trigger(
                &subject,
                super::ability(t, of),
                trigger,
                kind,
                you,
                player,
                attackers,
                words,
            )?
        }
        MatchedEvent::Block { blocker } => {
            let ClassifiedTrigger::Block = classified else {
                return Ok(None);
            };
            subject
                .matches(blocker, words)
                .then(|| info(Some(blocker), you, L::Count::ZERO))
        }
        MatchedEvent::Damage {
            source,
            to,
            amount,
            combat,
        } => {
            let ClassifiedTrigger::Damage(kind) = classified else {
                return Ok(None);
            };
            let dealt = damage::Dealt {
                source,
                to,
                amount,
                combat,
            };
            damage::source_side(
                s,
                &subject,
                &trigger.whose,
                you,
                kind,
                trigger.event,
                dealt,
                words,
            )
        }
        MatchedEvent::DealtDamage {
            source,
            to,
            amount,
            combat,
        } => {
            let ClassifiedTrigger::DealtDamage {
                to: taker,
                combat: combat_only,
            } = classified
            else {
                return Ok(None);
            };
            let dealt = damage::Dealt {
                source,
                to,
                amount,
                combat,
            };
            damage::recipient_side(
                s,
                &subject,
                &trigger.whose,
                you,
                taker,
                combat_only,
                dealt,
                words,
            )
        }
        MatchedEvent::DealtTotal {
            source,
            amount,
            combat,
        } => {
            use vellum_kernel::UnsignedNumber as _;
            let ClassifiedTrigger::DealsTotal { dealing, at_least } = classified else {
                return Ok(None);
            };
            (damage::counts(dealing, combat)
                && amount.to_u64() >= u64::from(at_least)
                && subject.matches(source, words))
            .then(|| info(Some(source), you, amount))
        }
        MatchedEvent::DesignationTaken {
            player,
            designation,
        } => {
            let ClassifiedTrigger::DesignationTaken(wanted) = classified else {
                return Ok(None);
            };
            (wanted == designation && whose(player)).then(|| info(None, player, L::Count::ZERO))
        }
        MatchedEvent::CombatDamageBatch {
            controller,
            player,
            sources,
        } => {
            let ClassifiedTrigger::CombatDamageBatch = classified else {
                return Ok(None);
            };
            if !whose(player) {
                return Ok(None);
            }
            let dealing = subject.count(sources, &words());
            if dealing > 0 {
                let count = i64::try_from(dealing)
                    .ok()
                    .and_then(L::Count::try_from_i64)
                    .ok_or(Full::here())?;
                // "That player": the one dealt damage, or for "to you", who dealt it.
                let dealt_to_you = trigger.whose == vellum_card::Players::You;
                let about = if dealt_to_you { controller } else { player };
                Some(info(None, about, count))
            } else {
                None
            }
        }
        // The face with the ability is the face up now, as the listeners were found by it.
        MatchedEvent::Transformed { object } => {
            let (ClassifiedTrigger::Transformed
            | ClassifiedTrigger::Enters(EntersTrigger::EntersOrTransforms)) = classified
            else {
                return Ok(None);
            };
            subject
                .matches(object, words)
                .then(|| info(Some(object), you, L::Count::ZERO))
        }
        MatchedEvent::DoorUnlocked { object, player, .. } => {
            (doors::unlocked(t, of, classified, e)
                && whose(player)
                && subject.matches(object, words))
            .then(|| info(Some(object), player, L::Count::ZERO))
        }
        MatchedEvent::TurnedFaceUp { object } => {
            let ClassifiedTrigger::TurnedFaceUp = classified else {
                return Ok(None);
            };
            subject
                .matches(object, words)
                .then(|| info(Some(object), you, L::Count::ZERO))
        }
        MatchedEvent::Step { step, active } => {
            let ClassifiedTrigger::Step(kind) = classified else {
                return Ok(None);
            };
            if !begins(kind, step, || s.current_step_is_first()) {
                return Ok(None);
            }
            // See CR 303.4b: "The object or player an Aura is attached to is called enchanted."
            let matches = if trigger.whose == vellum_card::Players::Enchanted {
                this.and_then(|slot| s.object(slot).enchanted_player()) == Some(active)
            } else {
                whose(active)
            };
            matches.then(|| info(None, active, L::Count::ZERO))
        }
        MatchedEvent::Tokens { controller, tokens } => {
            let ClassifiedTrigger::Tokens = classified else {
                return Ok(None);
            };
            if !whose(controller) {
                return Ok(None);
            }
            let matching = subject.count(tokens, &words());
            if matching > 0 {
                let count = i64::try_from(matching)
                    .ok()
                    .and_then(L::Count::try_from_i64)
                    .ok_or(Full::here())?;
                Some(info(None, controller, count))
            } else {
                None
            }
        }
        MatchedEvent::Cast {
            spell,
            controller,
            costs,
            from,
            replicates,
        } => {
            let ClassifiedTrigger::Cast(kind) = classified else {
                return Ok(None);
            };
            let from_matches = match kind {
                CastTrigger::Casts => true,
                CastTrigger::CastsFrom(origin) => origin == from,
                CastTrigger::CastsFromAmong(zones) => {
                    cast_number::played_from(s, zones, from, spell, controller)
                }
            };
            if !from_matches || !whose(controller) {
                return Ok(None);
            }
            let matches = if t.can_either(Capability::ManaValueAmount, Capability::ReadsChosen) {
                subject.matches_cast(spell, words)?
            } else {
                subject.matches(spell, words)
            };
            if matches && cast_number::matches(s, t, controller, trigger) {
                if of.source == Some(spell)
                    && let Some(paid) = paid_kinds(t, of, costs)
                {
                    of.controller = of.controller.with_cast_costs(paid);
                }
                let amount = if t.can_either(Capability::SpellsCast, Capability::Replicate) {
                    crate::casting::cast_amount(s, t, of, spell, replicates)?
                } else {
                    L::Count::ZERO
                };
                let info = info(Some(spell), controller, amount);
                Some(if !replicates.is_zero() && of.source == Some(spell) {
                    info.with_replicate_paid()
                } else {
                    info
                })
            } else {
                None
            }
        }
        MatchedEvent::Discard { object, .. } => {
            let ClassifiedTrigger::Discard = classified else {
                return Ok(None);
            };
            let discarder = s.object(object.slot).owner();
            discarder
                .filter(|&discarder| whose(discarder) && subject.matches(object, words))
                .map(|discarder| info(Some(object), discarder, L::Count::ZERO))
        }
        MatchedEvent::DiscardBatch { player, count } => {
            let ClassifiedTrigger::DiscardBatch = classified else {
                return Ok(None);
            };
            whose(player).then(|| info(None, player, count))
        }
        MatchedEvent::PutIntoGraveyard { object, from, .. } => {
            let ClassifiedTrigger::PutIntoGraveyard { from: wanted } = classified else {
                return Ok(None);
            };
            if trigger.batched || !wanted.is_none_or(|zone| zone == from) {
                return Ok(None);
            }
            graveyard::arrival(s, object, &trigger.whose, &subject, words)
        }
        MatchedEvent::LeavesGraveyard { object, .. } => {
            let ClassifiedTrigger::LeavesGraveyard = classified else {
                return Ok(None);
            };
            // "One or more cards" are matched together (`look_back`).
            if trigger.batched {
                return Ok(None);
            }
            graveyard::departure(s, object, &trigger.whose, &subject, words)
        }
        MatchedEvent::Draw { player, .. } => {
            let ClassifiedTrigger::Draw(_) = classified else {
                return Ok(None);
            };
            whose(player).then(|| info(None, player, L::Count::ZERO))
        }
        MatchedEvent::Targeted {
            object,
            controller,
            spell,
            place,
        } => {
            let ClassifiedTrigger::Targeted(kind) = classified else {
                return Ok(None);
            };
            // See CR 109.2: "If a spell or ability uses a description of an object that
            // includes a card type or subtype, but doesn't refer to a specific zone or include
            // the word 'card,' 'spell,' 'source,' or 'scheme,' it means a permanent of that
            // card type or subtype on the battlefield." A targeted card in another zone, such
            // as a graveyard, is not a permanent on the battlefield. A spell is only what a
            // trigger that says "spell" names.
            let named = match s.object(object.slot).zone() {
                Zone::Battlefield => true,
                Zone::Stack => trigger.subject.names_spells(),
                Zone::Library
                | Zone::Hand
                | Zone::Graveyard
                | Zone::Exile
                | Zone::Command
                | Zone::Nowhere
                | Zone::Merged => false,
            };
            if !named || !whose(controller) || !subject.matches(object, words) {
                return Ok(None);
            }
            let zero = L::Count::ZERO;
            match (kind, spell) {
                (TargetedTrigger::BecomesTarget, _) => Some(info(Some(object), controller, zero)),
                (TargetedTrigger::BecomesTargetOfSpell, None) => None,
                (_, Some(spell)) => Some(info(Some(spell), controller, zero)),
                // An ability is no object: the trigger records its place on the stack.
                (TargetedTrigger::BecomesTargetOfSpellOrAbility, None) => {
                    Some(info(None, controller, zero).with_stack_entry(place.into()))
                }
            }
        }
        MatchedEvent::Mutated { object, controller } => {
            let ClassifiedTrigger::Mutated = classified else {
                return Ok(None);
            };
            (whose(controller) && subject.matches(object, words))
                .then(|| info(Some(object), controller, L::Count::ZERO))
        }
        MatchedEvent::Blocked {
            attacker,
            blocker,
            first_for_attacker,
            first_for_blocker,
        } => {
            let ClassifiedTrigger::Blocked(kind) = classified else {
                return Ok(None);
            };
            let pair = blocked::Pair {
                attacker,
                blocker,
                first_for_attacker,
                first_for_blocker,
            };
            blocked::blocked(&subject, kind, pair, words)
        }
        MatchedEvent::Unblocked { attacker } => {
            let ClassifiedTrigger::Blocked(kind) = classified else {
                return Ok(None);
            };
            blocked::unblocked(&subject, kind, attacker, words)
        }
        MatchedEvent::CountersRemoved { object, kind, .. } => {
            let ClassifiedTrigger::CountersRemoved(wanted) = classified else {
                return Ok(None);
            };
            blocked::last_counter(&subject, wanted, object, kind, words)
        }
        // A permanent the subject accepts as it is now, just after it turned: a creature that
        // stopped being a Dwarf before it became tapped does not trigger "whenever a Dwarf you
        // control becomes tapped". The player is its controller.
        MatchedEvent::Tapped { object } | MatchedEvent::Untapped { object } => {
            let ((ClassifiedTrigger::Tapped, MatchedEvent::Tapped { .. })
            | (ClassifiedTrigger::Untapped, MatchedEvent::Untapped { .. })) = (classified, e)
            else {
                return Ok(None);
            };
            subject
                .matches(object, words)
                .then(|| info(Some(object), s.controller(object.slot), L::Count::ZERO))
        }
        MatchedEvent::Crime { player } => {
            let ClassifiedTrigger::Crime = classified else {
                return Ok(None);
            };
            whose(player).then(|| info(None, player, L::Count::ZERO))
        }
        // The player the Ring tempted.
        MatchedEvent::RingTempted { player } => {
            let ClassifiedTrigger::RingTempted = classified else {
                return Ok(None);
            };
            whose(player).then(|| info(None, player, L::Count::ZERO))
        }
        // A spell cast, or a copy of one put on the stack (see CR 707.10), which its
        // controller copied.
        MatchedEvent::Copied {
            spell, controller, ..
        } => {
            let ClassifiedTrigger::CastOrCopy = classified else {
                return Ok(None);
            };
            (whose(controller) && subject.matches(spell, words))
                .then(|| info(Some(spell), controller, L::Count::ZERO))
        }
        // A land played or a spell cast (see CR 701.18b), from the zone it was in before.
        MatchedEvent::Played {
            object,
            player,
            from,
        } => {
            let ClassifiedTrigger::PlaysFrom(zones) = classified else {
                return Ok(None);
            };
            let player = player.unwrap_or_else(|| s.controller(object.slot));
            (whose(player)
                && cast_number::played_from(s, zones, from, object, player)
                && subject.matches(object, words))
            .then(|| info(Some(object), player, L::Count::ZERO))
        }
        // A player who gains 0 life has no life gain event (see CR 119.9).
        MatchedEvent::LifeGained { player, amount, .. } => {
            let ClassifiedTrigger::LifeGained = classified else {
                return Ok(None);
            };
            if !whose(player) || amount <= L::Life::ZERO {
                return Ok(None);
            }
            // More life than the trigger's amount holds continues the game in `Large`.
            let amount = amount.to_layout::<L::Count>().ok_or_else(Full::here)?;
            Some(info(None, player, amount))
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
            let ClassifiedTrigger::CountersPut(wanted) = classified else {
                return Ok(None);
            };
            counters::put(&subject, wanted, (object, kind, count, by), whose, words)
        }
        // The player who acted, and for a crew or saddle the Vehicle or Mount. An act of the
        // trigger's set by a player it is for, or an expend whose threshold was crossed
        // (see CR 700.14). The subject is the creature that crewed or saddled, or the Vehicle
        // or Mount that became crewed or saddled; a player's act and day and night changing
        // have none.
        MatchedEvent::Acted {
            act,
            player,
            by,
            object,
            before,
            after,
            ..
        } => {
            if let ClassifiedTrigger::Acted(acts) = classified {
                let about = match act {
                    Act::Crews | Act::Saddles => Some(by),
                    Act::BecomesCrewed | Act::BecomesSaddled => Some(object),
                    Act::Scry
                    | Act::Surveil
                    | Act::SearchOwnLibrary
                    | Act::DayNightChanges
                    | Act::GivesGift
                    | Act::ManifestsDread
                    | Act::Expend
                    | Act::ActivatesExhaust
                    | Act::ActivatesExhaustMana
                    | Act::Airbends
                    | Act::Earthbends
                    | Act::Firebends
                    | Act::Waterbends
                    | Act::Forages => None,
                };
                let subject_matches = match about {
                    Some(Some(about)) => subject.matches(about, words),
                    Some(None) => false,
                    None => true,
                };
                (acts.has(act) && whose(player) && subject_matches).then(|| {
                    let info = info(object, player, L::Count::ZERO);
                    // The exhaust ability is on top of the stack, and is no object: the
                    // trigger records its place, for "copy it".
                    if act == Act::ActivatesExhaust {
                        info.with_stack_entry(s.stack().len() - 1)
                    } else {
                        info
                    }
                })
            } else if let ClassifiedTrigger::Expended(n) = classified {
                (act == Act::Expend
                    && before.to_i64() < i64::from(n)
                    && i64::from(n) <= after.to_i64()
                    && whose(player))
                .then(|| info(None, player, L::Count::ZERO))
            } else {
                return Ok(None);
            }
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
        MatchedEvent::TappedForMana { object, player } => {
            let ClassifiedTrigger::TappedForMana = classified else {
                return Ok(None);
            };
            (whose(player) && subject.matches(object, words))
                .then(|| info(Some(object), player, L::Count::ZERO))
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
    })
}

/// Whether a triggered ability that triggers only once each turn
/// ([`crate::card::Ability::triggers_once_each_turn`]) may trigger now, recording that it has
/// if so: its source has not had it trigger this turn. The record is the one an activated
/// ability's "Activate only once each turn" keeps, which the turn clears. An ability with no
/// source object has nothing to keep it on and always triggers. Asked only in a game whose
/// table has [`Capability::AbilityUsedThisTurn`], which such an ability sets.
///
/// No rule defines the sentence; speed's ability uses it (see [CR 702.179d]): "This ability
/// triggers only once each turn."
///
/// [CR 702.179d]: https://yawgatog.com/resources/magic-rules/#R702179d
#[cold]
#[inline(never)]
pub(super) fn first_this_turn<L: Layout>(
    s: &mut State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
) -> Result<bool, Full> {
    let Some(source) = of.source.filter(|&source| s.is_current(source)) else {
        return Ok(true);
    };
    let ability = vellum_kernel::memos::AbilityKey::numbered(of.ability.number());
    if s.ability_used_this_turn(source.slot, ability) {
        return Ok(false);
    }
    s.mark_ability_used(source.slot, ability)?;
    Ok(true)
}

/// Whether a triggered ability that says "Do this only once each turn"
/// ([`crate::card::Ability::do_only_once_each_turn`]) may trigger now: its source's
/// controller has not taken its action this turn ([CR 603.2h]): "A triggered ability may
/// have an instruction followed by “Do this only once each turn.” This ability triggers only
/// if its source’s controller has not yet taken the indicated action that turn." The action
/// is recorded on the source as the ability resolves ([`took_action_once`]), in the record
/// an activated ability's "Activate only once each turn" keeps, which the turn clears. Nothing
/// is recorded here, so a trigger whose action is declined leaves the ability free to trigger
/// again. An ability with no source object always triggers.
///
/// [CR 603.2h]: https://yawgatog.com/resources/magic-rules/#R6032h
#[cold]
#[inline(never)]
pub(crate) fn action_not_taken<L: Layout>(
    s: &State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
) -> bool {
    let Some(source) = of.source.filter(|&source| s.is_current(source)) else {
        return true;
    };
    let ability = vellum_kernel::memos::AbilityKey::numbered(of.ability.number());
    !s.ability_used_this_turn(source.slot, ability)
}

/// Records that the controller of a resolving "Do this only once each turn" ability took its
/// action, answering yes or paying, so the ability doesn't trigger again this turn (see
/// [`action_not_taken`]). Kept on the ability's source while it is the same object; a source
/// that has left is a new object, whose ability may trigger.
#[cold]
#[inline(never)]
pub(crate) fn took_action_once<L: Layout>(
    s: &mut State<L>,
    of: &AbilityRef<L, TriggeredAbility>,
) -> Result<(), Full> {
    let Some(source) = of.source.filter(|&source| s.is_current(source)) else {
        return Ok(());
    };
    let ability = vellum_kernel::memos::AbilityKey::numbered(of.ability.number());
    if !s.ability_used_this_turn(source.slot, ability) {
        s.mark_ability_used(source.slot, ability)?;
    }
    Ok(())
}

/// Whether a triggered ability that says "for the first time each turn"
/// ([`crate::card::Ability::first_time_each_turn`]) triggers on `e`, an event that matched its
/// whole trigger. For a player's life gain or loss, it is that player's first this turn: the
/// gain says so, and a loss is the first when all the life the player lost this turn is the
/// life this loss took, which the count already holds. Combat damage is one loss for each
/// player in each damage step. Attended Healer's ruling: "An ability that triggers whenever
/// you gain life 'for the first time each turn' won't trigger if you gain life during a turn
/// before the permanent with that ability is on the battlefield, even if you gain life again
/// later in the turn."
///
/// For an event that happens to the ability's own object, its first is the first since the
/// turn began that the object had the ability, which the object records as an activated
/// ability's "Activate only once each turn" does, and the turn clears. The record is written
/// before any intervening "if" is checked, so a first time whose condition is false still uses
/// it up. No rule defines the phrase.
#[cold]
#[inline(never)]
pub(super) fn first_time<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    e: &MatchedEvent<L>,
) -> Result<bool, Full> {
    if let MatchedEvent::LifeGained { first, .. } = *e {
        return Ok(first);
    }
    if let MatchedEvent::LifeLost { player, amount } = *e {
        return Ok(s
            .counted(
                t,
                crate::state::Count::LifeLost,
                vellum_card::Span::ThisTurn,
                player,
            )
            .to_i64()
            == amount.to_i64());
    }
    first_this_turn(s, of)
}

/// Reads the source spell's paid costs for the intervening condition (see [CR 603.4]).
/// The trigger retains the costs in case the spell leaves the stack before the trigger
/// resolves (see [CR 608.2h]): "the effect uses the object's last known information."
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[allow(
    clippy::disallowed_methods,
    reason = "reads the casting options printed on the face the source spell was cast as"
)]
fn paid_kinds<L: Layout>(
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    costs: Castings,
) -> Option<CastingKinds> {
    let face = t.def(of.card).face(of.face);
    // With neither printed options nor a granted cost, no condition can read a paid cost.
    if face.casting.is_empty() && costs.is_empty() {
        return None;
    }
    Some(costs.kinds(face, t.keyed_grants()))
}
