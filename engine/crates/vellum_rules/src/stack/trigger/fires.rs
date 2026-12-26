//! Whether one triggered ability fires on one classified event, and with what object, player
//! and amount ([`fires`]).
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use vellum_card::Filter;
use vellum_kernel::Number as _;
use vellum_kernel::filter::Evaluate as _;
use vellum_kernel::listener::{CastTrigger, ClassifiedTrigger, EntersTrigger, TargetedTrigger};

use super::entered::{self, entered_amount};
use super::subject::MatchSubject;
use super::{
    acts, attack, begins, blocked, cast_number, counters, damage, doors, graveyard, permanents,
    tapping,
};
use crate::card::{CastingKinds, Castings, Trigger, Words};
use crate::filter::is_for;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{MatchedEvent, Reason};
use crate::state::TriggeredAbility;
use crate::state::{
    AbilityRef, ObjectRef, RuleKind, StackEntry, StackItem, State, TriggerInfo, Zone,
};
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
    let Ok(classified) = ClassifiedTrigger::of(trigger) else {
        return Ok(None);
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
    // See CR 303.4b: "The object or player an Aura is attached to is called enchanted."
    let whose = |player: Seat| {
        if trigger.whose == vellum_card::Players::Enchanted {
            this.and_then(|slot| s.object(slot).enchanted_player()) == Some(player)
        } else {
            is_for(&trigger.whose, player, you)
        }
    };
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
        // The plotted card, whose ability its owner controls (see CR 113.8).
        MatchedEvent::BecomesPlotted { card } => {
            let ClassifiedTrigger::BecomesPlotted = classified else {
                return Ok(None);
            };
            (subject.matches(card, words)).then(|| info(Some(card), you, L::Count::ZERO))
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
                // A card can only have been in its owner's library, graveyard, or hand (see CR
                // 400.3: "If an object would go to any library, graveyard, or hand other than its
                // owner's, it goes to its owner's corresponding zone").
                EntersTrigger::EntersFrom(zone)
                    if matches!(zone, Zone::Graveyard | Zone::Library | Zone::Hand)
                        && trigger.whose != vellum_card::Players::EachPlayer
                        && !graveyard::owner(s, object, you, true).is_some_and(&whose) =>
                {
                    None
                }
                EntersTrigger::EntersFromOrCastFrom(zone)
                    if !super::entered::came_from(s, object.slot, from, zone) =>
                {
                    None
                }
                // The amount is the X its spell was cast with
                // ([CR 107.3m](https://yawgatog.com/resources/magic-rules/#R1073m)): "If an object's
                // enters-the-battlefield triggered ability ... refers to X, and the spell that became
                // that object as it resolved had a value of X chosen for any of its costs, the value
                // of X for that ability is the same as the value of X for that spell".
                EntersTrigger::Enters
                | EntersTrigger::EntersFrom(_)
                | EntersTrigger::EntersFromOrCastFrom(_)
                | EntersTrigger::EntersOrTransforms => subject
                    .matches(object, words)
                    .then(|| info(Some(object), you, entered_amount(s, t, of, object))),
                // Matched as the ability is put on the stack (`super::caused`).
                EntersTrigger::AbilityTriggers => None,
                EntersTrigger::EntersTransformed => {
                    (super::entered::transformed(s, t, object.slot)
                        && subject.matches(object, words))
                    .then(|| info(Some(object), you, L::Count::ZERO))
                }
                // Triggers are matched as the move finishes, before anything else can tap or untap
                // the permanent, so whether it is tapped now is whether it entered tapped (CR 603.2).
                EntersTrigger::EntersUntapped => (!s.object(object.slot).is_tapped()
                    && subject.matches(object, words))
                .then(|| info(Some(object), you, s.x_of(object.slot))),
                // As it enters, before anything can take it out of combat (see CR 508.4).
                EntersTrigger::EntersAttacking => (s.object(object.slot).is_attacking()
                    && subject.matches(object, words))
                .then(|| info(Some(object), you, L::Count::ZERO)),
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
            use vellum_kernel::UnsignedNumber as _;
            let (taker, combat_only) =
                if let ClassifiedTrigger::DealtDamage { to, combat } = classified {
                    (to, combat)
                } else if let ClassifiedTrigger::DealtDamageAtLeast(n) = classified
                    && amount.to_u64() >= u64::from(n)
                {
                    (vellum_card::DamageTaker::Permanent, false)
                } else {
                    return Ok(None);
                };
            let dealt = damage::Dealt {
                source,
                to,
                amount,
                combat,
            };
            damage::recipient_side(s, &subject, whose, taker, combat_only, dealt, words)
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
                && subject.matches_source(source, words))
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
            battle,
            sources,
        } => {
            let ClassifiedTrigger::CombatDamageBatch { battles } = classified else {
                return Ok(None);
            };
            // "A battle" is any, whoever protects it.
            if !(if battle { battles } else { whose(player) }) {
                return Ok(None);
            }
            let dealing = subject.count(sources, &words());
            if dealing > 0 {
                let count = i64::try_from(dealing)
                    .ok()
                    .and_then(L::Count::try_from_i64)
                    .ok_or(Full::here())?;
                // "That player": the one dealt damage, or for "to you", who dealt it.
                let dealt_to_you = !battle && trigger.whose == vellum_card::Players::You;
                let about = if dealt_to_you { controller } else { player };
                Some(info(None, about, count))
            } else {
                None
            }
        }
        // For "this", the face with the ability is the face up now, as the listeners were found by
        // it. A filter reads the permanent with its new face up.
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
        // The trigger's players are who turned it: "Whenever you turn a permanent face up".
        MatchedEvent::TurnedFaceUp { object, by } => {
            let ClassifiedTrigger::TurnedFaceUp = classified else {
                return Ok(None);
            };
            // The amount is the X chosen as the ability's own source was turned face up
            // (see CR 702.168e), which the ability keeps if that permanent leaves.
            let x = || {
                if of.source == Some(object) {
                    s.x_of(object.slot)
                } else {
                    L::Count::ZERO
                }
            };
            (whose(by) && subject.matches(object, words)).then(|| info(Some(object), you, x()))
        }
        MatchedEvent::Step { step, active } => {
            let ClassifiedTrigger::Step(kind) = classified else {
                return Ok(None);
            };
            if !begins(kind, step, || s.current_step_is_first()) {
                return Ok(None);
            }
            whose(active).then(|| info(None, active, L::Count::ZERO))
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
                let token = (trigger.event == vellum_card::TriggerEvent::CreatesTokenEach)
                    .then(|| tokens.sole().map(|slot| s.object_ref(slot)))
                    .flatten();
                Some(info(token, controller, count))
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
            // A rule may give the spell a keyword the filter asks for, such as convoke.
            let matches = if t.can_either(Capability::ManaValueAmount, Capability::ReadsChosen)
                || !t.rules_of(RuleKind::GrantPayment).is_empty()
            {
                subject.matches_cast(spell, controller, words)?
            } else {
                subject.matches(spell, words)
            };
            if matches && cast_number::matches(s, t, controller, trigger) {
                if of.source == Some(spell)
                    && let Some(paid) = paid_kinds(t, of, costs)
                {
                    of.controller = of.controller.with_cast_costs(paid);
                }
                let amount = if let Some(spent) = entered::cast_amount(s, t, of, spell) {
                    spent
                } else if t.can_either(Capability::SpellsCast, Capability::Replicate) {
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
        // The amount is how many of the cards the trigger is about.
        MatchedEvent::DiscardBatch { player, cards } => {
            let ClassifiedTrigger::DiscardBatch = classified else {
                return Ok(None);
            };
            if !whose(player) {
                return Ok(None);
            }
            let discarded = super::batches::discards_of(&subject, cards, &words());
            if discarded.is_empty() {
                None
            } else {
                let count = L::Count::try_from_i64(discarded.count().into()).ok_or(Full::here())?;
                Some(info(None, player, count))
            }
        }
        MatchedEvent::PutIntoGraveyard { object, from, .. } => {
            let ClassifiedTrigger::PutIntoGraveyard { from: wanted } = classified else {
                return Ok(None);
            };
            if trigger.batched
                || !wanted.contains(from)
                || super::times::arrival_is_silent(s, t, object.slot, from, trigger)
            {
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
            if let Some(slot) = this
                && crate::continuous::rule_change::ward_never_triggers(s, t, slot)
                && super::ability(t, of).ward_cost().is_some()
            {
                return Ok(None);
            }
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
                | Zone::Merged
                | Zone::Outside => false,
            };
            if !named || !whose(controller) || !subject.matches(object, words) {
                return Ok(None);
            }
            let zero = L::Count::ZERO;
            match (kind, spell) {
                (TargetedTrigger::BecomesTarget, _) => Some(info(Some(object), controller, zero)),
                (
                    TargetedTrigger::BecomesTargetOfSpell
                    | TargetedTrigger::BecomesTargetOfSpellPermanent
                    | TargetedTrigger::BecomesTargetOfSpellOf(_),
                    None,
                )
                | (
                    TargetedTrigger::BecomesTargetOfBackupAbility
                    | TargetedTrigger::BecomesTargetOfAbilityOf(_),
                    Some(_),
                ) => None,
                (TargetedTrigger::BecomesTargetOfAbilityOf(filter), None) => {
                    ability_source_matches(s, t, place, filter, you, &words())
                        .then(|| info(Some(object), controller, zero))
                }
                (TargetedTrigger::BecomesTargetOfSpellPermanent, Some(_)) => {
                    Some(info(Some(object), controller, zero))
                }
                (TargetedTrigger::BecomesTargetOfSpellOf(filter), Some(spell))
                    if !filter.matches(s, t, spell.slot, you, &words()) =>
                {
                    None
                }
                (_, Some(spell)) => Some(info(Some(spell), controller, zero)),
                (TargetedTrigger::BecomesTargetOfBackupAbility, None)
                    if !is_backup(s, t, place) =>
                {
                    None
                }
                // An ability is no object: the trigger records its place on the stack.
                (TargetedTrigger::BecomesTargetOfSpellOrAbility, None) => {
                    Some(info(None, controller, zero).with_stack_entry(place.into()))
                }
                // It records the ability's source too, by which one that has been countered is
                // still copied ([`State::departed_ability`]).
                (TargetedTrigger::BecomesTargetOfBackupAbility, None) => {
                    let place: usize = place.into();
                    let source = (s.stack().get(place)).and_then(StackEntry::source);
                    Some(info(source, controller, zero).with_stack_entry(place))
                }
            }
        }
        MatchedEvent::Mutated { object, controller } => {
            let ClassifiedTrigger::Mutated = classified else {
                return Ok(None);
            };
            // It carries how often the creature has mutated, for "up to X target creatures": the
            // number of targets is settled as they are chosen (see CR 601.2c).
            (whose(controller) && subject.matches(object, words))
                .then(|| info(Some(object), controller, s.times_mutated(object.slot)))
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
        MatchedEvent::CountersRemoved {
            object,
            kind,
            amount,
        } => blocked::counters_removed(&subject, &classified, object, (kind, amount), words),
        MatchedEvent::Tapped { object, .. } | MatchedEvent::Untapped { object } => {
            tapping::turned(&subject, &classified, e, object, whose, words)
        }
        // One of the permanents that the trigger is about together, so it names none of them.
        MatchedEvent::TappedTogether { object } => subject
            .matches(object, words)
            .then(|| info(None, you, L::Count::ZERO)),
        // Excess damage dealt to a permanent (see CR 120.10). Batched ("one or more") triggers name
        // none of them; unbatched ("a creature") triggers name it and carry the excess damage.
        MatchedEvent::ExcessDamage {
            object,
            amount,
            combat,
        } => ((!combat
            || matches!(
                classified,
                ClassifiedTrigger::ExcessDamage { combat_too: true }
            ))
            && subject.matches(object, words))
        .then(|| info((!trigger.batched).then_some(object), you, amount)),
        MatchedEvent::UntappedInStep { player, permanents } if whose(player) => {
            permanents::untapped_in_step(&subject, player, permanents, words)?
        }
        MatchedEvent::UntappedInStep { .. } => None,
        MatchedEvent::BecomesAttached { attachment, host } => {
            permanents::became_attached(&subject, &classified, attachment, host, words)
        }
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
            result,
            natural,
            source,
            ..
        } => {
            let heard = matches!(classified, ClassifiedTrigger::RolledDice)
                || matches!(classified, ClassifiedTrigger::RolledNatural(n) if n == natural);
            (heard && whose(player)).then(|| info(source, player, L::Count::from(result)))
        }
        // Once for each flip won (see CR 705.2).
        MatchedEvent::FlipWon { player, source } => {
            let heard = matches!(classified, ClassifiedTrigger::FlipWon);
            (heard && whose(player)).then(|| info(Some(source), player, L::Count::ONE))
        }
        // A spell cast, or a copy of one put on the stack (see CR 707.10), which its
        // controller copied.
        // A copy isn't cast (see CR 707.10), so it has no number among the casts.
        MatchedEvent::Copied {
            spell,
            controller,
            cast,
            ..
        } => {
            let ClassifiedTrigger::CastOrCopy = classified else {
                return Ok(None);
            };
            (whose(controller)
                && subject.matches(spell, words)
                && (!cast || cast_number::matches(s, t, controller, trigger)))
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
            let ClassifiedTrigger::LifeLostExactly(n) = classified else {
                return Ok(None);
            };
            (whose(player) && amount.to_i64() == i64::from(n))
                .then(|| info(None, you, L::Count::from(n)))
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
                let info = counters::reached(&subject, (kind, threshold), placed, whose, words);
                return Ok(info);
            }
            let wanted = if let ClassifiedTrigger::CountersPut(wanted) = classified {
                wanted
            } else if let ClassifiedTrigger::CountersPutAnywhere = classified {
                None
            } else {
                return Ok(None);
            };
            let info = counters::put(&subject, wanted, placed, whose, words);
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
            &subject,
            &classified,
            (act, player, by, object),
            (before, after, amount),
            whose(player),
            words,
        ),
        MatchedEvent::PhasesIn { object } => {
            let ClassifiedTrigger::PhasesIn = classified else {
                return Ok(None);
            };
            subject
                .matches(object, words)
                .then(|| info(Some(object), you, L::Count::ZERO))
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
        MatchedEvent::TappedForMana { object, player } => {
            let ClassifiedTrigger::TappedForMana = classified else {
                return Ok(None);
            };
            (whose(player) && subject.matches(object, words))
                .then(|| info(Some(object), player, L::Count::ZERO))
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
    })
}

/// Whether the stack entry at `place` is a backup ability ([`vellum_card::Ability::as_backup`]).
#[cold]
#[inline(never)]
fn is_backup<L: Layout>(s: &State<L>, t: &GameTable, place: L::Index) -> bool {
    let place: usize = place.into();
    (s.stack().get(place)).is_some_and(|entry| {
        matches!(entry.item, StackItem::Triggered { ref of, .. }
            if super::ability(t, of).as_backup().is_some())
    })
}

/// Whether the ability at `place` on the stack has a source that `filter` accepts, for a
/// trigger on becoming its target (see [CR 603.2]): "Whenever a game event or game state
/// matches a triggered ability’s trigger event, that ability automatically triggers." A source
/// that has already left, as one sacrificed to pay for the ability has, is not asked.
///
/// [CR 603.2]: https://yawgatog.com/resources/magic-rules/#R6032
#[cold]
#[inline(never)]
fn ability_source_matches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    place: L::Index,
    filter: &Filter,
    you: Seat,
    words: &Words,
) -> bool {
    let place: usize = place.into();
    let source = (s.stack().get(place)).and_then(StackEntry::source);
    source.is_some_and(|source| {
        s.object_ref(source.slot) == source && filter.matches(s, t, source.slot, you, words)
    })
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
