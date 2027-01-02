//! Whether one triggered ability fires on one classified event, and with what object, player
//! and amount ([`fires`]).
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use vellum_card::{Dealing, ZoneSet};
use vellum_kernel::Number as _;
use vellum_kernel::listener::{CastTrigger, ClassifiedTrigger, EntersTrigger};

use super::entered::{self, entered_amount};
use super::subject::MatchSubject;
use super::targeted::{self, Targeting};
use super::{
    attack, begins, blocked, cast_number, damage, doors, graveyard, permanents, player_targeted,
    step, tapping,
};
use crate::bitboard::Bitboard;
use crate::card::{Trigger, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{MatchedEvent, Reason};
use crate::state::TriggeredAbility;
use crate::state::{AbilityRef, ObjectRef, RuleKind, State, TriggerInfo, Zone};
use crate::table::{Capability, GameTable};

mod other;

/// Whether a trigger of a source controlled by `you` fires on `e`, an event of the kind it
/// listens to, and with what: the event's object if it is the trigger's subject, the
/// event's player if the trigger is for them, and an amount. A trigger of the spell being
/// cast also keeps its source's paid costs in `of`.
///
/// Each kind of event says what it is about, and the subject and the players are read the
/// same way for every one ([`MatchSubject`], [`is_for`]). The card table has refused
/// every trigger this would not match ([`vellum_kernel::listener::listens_to`]).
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
    // A trigger that restricts the player by counter count checks it as the event occurs (see CR 603.2).
    let whose = |player: Seat| {
        if trigger.whose == vellum_card::Players::Enchanted {
            this.and_then(|slot| s.object(slot).enchanted_player()) == Some(player)
        } else if trigger.whose == vellum_card::Players::Monarch {
            // "The monarch's end step" is theirs who is the monarch as it begins (see CR 603.2).
            s.holder(vellum_card::PlayerDesignation::Monarch) == Some(player)
        } else if let vellum_card::Players::Who(
            inner,
            vellum_card::Condition::Compare(
                vellum_card::Amount::PlayerCounters(vellum_card::Players::You, kind),
                op,
                vellum_card::Amount::Fixed(n),
            ),
        ) = trigger.whose
        {
            s.is_for(inner, player, you)
                && op.holds(
                    i32::try_from(vellum_kernel::UnsignedNumber::to_u64(
                        s.player_counters_of(player, *kind),
                    ))
                    .unwrap_or(i32::MAX),
                    i32::from(*n),
                )
        } else {
            s.is_for(&trigger.whose, player, you)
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
        // "That player" is the opponent whose spell or ability caused the discard.
        MatchedEvent::DiscardedByOpponent {
            object,
            discarder,
            opponent,
        } => (whose(discarder) && subject.matches(object, words))
            .then(|| info(Some(object), opponent, L::Count::ZERO)),
        // The plotted card, whose ability its owner controls (see CR 113.8).
        MatchedEvent::BecomesPlotted { card } => {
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
                // The player who put it there, whoever controls it (see CR 110.2a).
                EntersTrigger::PutOntoBattlefieldBy => {
                    let player = s.put_onto_battlefield_by(object.slot);
                    (whose(player) && subject.matches_entering(object, words))
                        .then(|| info(Some(object), player, L::Count::ZERO))
                }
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
                        && !graveyard::owner(s, object, you, true).is_some_and(whose) =>
                {
                    None
                }
                // "Or you cast it from a graveyard": not one another player cast, though its spell or
                // the permanent came under your control (see CR 601.2).
                EntersTrigger::EntersFromOrCastFrom(zone)
                    if !super::entered::came_from(s, object.slot, from, zone)
                        || from != zone
                            && trigger.whose != vellum_card::Players::EachPlayer
                            && !s.caster_of_permanent(object.slot).is_some_and(whose) =>
                {
                    None
                }
                // "Whenever a creature enchanted player controls enters, that player loses 1 life", or
                // one an opponent controls: the ability carries this player, whom it still names once
                // the Aura has left or another player controls the permanent.
                EntersTrigger::Enters if trigger.whose != vellum_card::Players::EachPlayer => {
                    let player = s.controller(object.slot);
                    (whose(player) && subject.matches_entering(object, words))
                        .then(|| info(Some(object), player, entered_amount(s, t, of, object)))
                }
                // The amount is the X its spell was cast with
                // ([CR 107.3m](https://yawgatog.com/resources/magic-rules/#R1073m)): "If an object's
                // enters-the-battlefield triggered ability ... refers to X, and the spell that became
                // that object as it resolved had a value of X chosen for any of its costs, the value
                // of X for that ability is the same as the value of X for that spell".
                EntersTrigger::Enters
                | EntersTrigger::EntersFrom(_)
                | EntersTrigger::EntersFromOrCastFrom(_)
                | EntersTrigger::EntersOrTransforms => {
                    subject.matches_entering(object, words).then(|| {
                        let player = super::entered::recorded_player(s, t, of, object);
                        info(Some(object), player, entered_amount(s, t, of, object))
                    })
                }
                // Matched as the ability is put on the stack (`super::caused`).
                EntersTrigger::AbilityTriggers
                | EntersTrigger::OwnAbilityTriggers
                | EntersTrigger::FinalChapterTriggers => None,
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
                // Only the ability's controller's own hand is "your hand" (see CR 400.3).
                EntersTrigger::EntersFromOutsideHand
                    if from == Zone::Hand
                        && graveyard::owner(s, object, you, false) == Some(you) =>
                {
                    None
                }
                EntersTrigger::EntersFromOutsideHand => subject
                    .matches_entering(object, words)
                    .then(|| info(Some(object), s.controller(object.slot), L::Count::ZERO)),
                // Every entry but a land played (see CR 305.4).
                EntersTrigger::EntersUnplayed => (reason != Reason::Play
                    && subject.matches_entering(object, words))
                .then(|| info(Some(object), you, L::Count::ZERO)),
                // Counted again as it is put on the stack (`super::entered::count_again`).
                EntersTrigger::EntersCounting(kind) => subject
                    .matches(object, words)
                    .then(|| info(Some(object), you, s.counters_of(object.slot, kind))),
                EntersTrigger::EntersAttached(host) => {
                    super::permanents::fires_entering_attached(&subject, object, host, words)
                }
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
            attack::attack_trigger(&subject, of, trigger, kind, you, player, attackers, words)?
        }
        MatchedEvent::Block { blocker, block } => {
            let ClassifiedTrigger::Block = classified else {
                return Ok(None);
            };
            blocked::declares(&subject, trigger.batched, (blocker, block), &words)
                .then(|| info(Some(blocker), you, L::Count::ZERO))
        }
        MatchedEvent::Damage {
            source,
            to,
            amount,
            excess,
            combat,
            dealers,
        } => {
            let ClassifiedTrigger::Damage(kind) = classified else {
                return Ok(None);
            };
            let dealt = damage::Dealt {
                source,
                to,
                amount,
                combat,
                dealers,
            };
            let mut info = damage::source_side(
                s,
                &subject,
                &trigger.whose,
                you,
                kind,
                trigger.event,
                dealt,
                words,
            );
            if combat
                && t.can(Capability::ExcessDamage)
                && let Some(ref mut carried) = info
                && let Some(cond) = super::ability(t, of).condition()
            {
                let mut reads_excess = false;
                cond.walk(&mut |node| {
                    if matches!(
                        node,
                        vellum_card::Node::Amount(vellum_card::Amount::ExcessDamage(
                            vellum_card::Objects::TriggeredOn
                        ))
                    ) {
                        reads_excess = true;
                    }
                });
                if reads_excess {
                    carried.amount = excess;
                }
            }
            if t.can(Capability::NamesDefenderOfDamage)
                && super::ability(t, of).names_defender_of_damage()
            {
                info.and_then(|info| damage::with_defender(s, source, info))
            } else {
                info
            }
        }
        MatchedEvent::DealtDamage {
            source,
            to,
            amount,
            combat,
            dealers,
        } => {
            use vellum_kernel::UnsignedNumber as _;
            let (taker, dealing) =
                if let ClassifiedTrigger::DealtDamage { to, dealing } = classified {
                    (to, dealing)
                } else if let ClassifiedTrigger::DealtDamageAtLeast(n) = classified
                    && amount.to_u64() >= u64::from(n)
                {
                    (vellum_card::DamageTaker::Permanent, Dealing::Any)
                } else {
                    return Ok(None);
                };
            let dealt = damage::Dealt {
                source,
                to,
                amount,
                combat,
                dealers,
            };
            // "One of the chosen players": the two that the permanent remembers choosing.
            if trigger.whose == vellum_card::Players::OneOfChosen {
                let chosen = (of.source).map(|source| s.two_players_chosen_by(source));
                let whose = |player| chosen.is_some_and(|chosen| chosen.contains(player));
                return Ok(damage::recipient_side(
                    s, &subject, whose, taker, dealing, dealt, words,
                ));
            }
            damage::recipient_side(s, &subject, whose, taker, dealing, dealt, words)
        }
        MatchedEvent::DealtTotal {
            source,
            amount,
            combat,
            hit_player: _,
            permanents,
            shares,
            tokens: _,
        } => {
            let ClassifiedTrigger::DealsTotal = classified else {
                return Ok(None);
            };
            let total = damage::Total {
                source,
                amount,
                permanents,
                shares,
            };
            damage::total_counts(&subject, trigger.event, total, combat, words)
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
        MatchedEvent::CombatDamageToPlayersTogether { .. } => {
            let (ClassifiedTrigger::CombatDamageToPlayersTogether
            | ClassifiedTrigger::OpponentsHitTogether) = classified
            else {
                return Ok(None);
            };
            Some(info(None, you, L::Count::ZERO))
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
            let theirs = if step::is_of_hosts_controller(trigger) {
                step::controls_host(&subject, active)
            } else if step::is_of_chosen(trigger) {
                step::is_chosen_player(&subject, active)
            } else {
                whose(active)
            };
            theirs.then(|| {
                // "That creature" is what the source is attached to as the ability triggers,
                // though the source may have moved by the time it resolves (see CR 303.4b): "The
                // object or player an Aura is attached to is called enchanted."
                let host = matches!(trigger.subject, vellum_card::Subject::AttachedTo)
                    .then(|| this.and_then(|slot| s.object(slot).attached_to()))
                    .flatten()
                    .map(|slot| s.object_ref(slot));
                info(host, active, L::Count::ZERO)
            })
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
                    .then(|| tokens.one_per_stack().sole().map(|slot| s.object_ref(slot)))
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
            let played = |zones| cast_number::played_from(s, zones, from, spell, controller);
            let from_matches = match kind {
                CastTrigger::Casts => true,
                CastTrigger::CastsFrom(zone) => played(ZoneSet::of(zone)),
                CastTrigger::CastsFromAmong(zones) => played(zones),
                CastTrigger::UsingTeamwork => super::paid_kinds::used_teamwork(s, t, spell, costs),
            };
            if !from_matches || !whose(controller) {
                return Ok(None);
            }
            // A rule may give the spell a keyword the filter asks for, such as convoke.
            let matches = if t.can_either(Capability::ManaValueAmount, Capability::ReadsChosen)
                || !t.rules_of(RuleKind::GrantPayment).is_empty()
            {
                subject.matches_cast(spell, controller, of.source, words)?
            } else {
                subject.matches(spell, words)
            };
            if matches && cast_number::matches(s, t, controller, trigger) {
                if of.source == Some(spell)
                    && let Some(paid) = super::paid_kinds::paid_kinds(t, of, costs)
                {
                    of.controller = of.controller.with_cast_costs(paid);
                }
                let own_x = (of.source == Some(spell))
                    .then(|| entered::own_spell_x(s, t, of, spell))
                    .flatten();
                let amount = if let Some(x) = own_x {
                    x
                } else if t.can(Capability::CountsSpellTargets)
                    && let Some(n) = super::spell_targets::counted(s, t, trigger, of, spell)
                {
                    n
                } else if let Some(spent) = entered::cast_amount(s, t, of, spell) {
                    spent
                } else if t.can_either(Capability::SpellsCast, Capability::Replicate) {
                    crate::casting::cast_amount(s, t, of, spell, replicates)?
                } else {
                    L::Count::ZERO
                };
                let recorded = entered::cast_player(s, t, of, spell, controller);
                let info = info(Some(spell), recorded, amount);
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
                .map(|discarder| {
                    // "If it has madness" is asked again as the ability resolves, when a rule change
                    // that gave the card madness may be gone.
                    let given = u8::from(s.is_given_madness(t, object.slot));
                    info(Some(object), discarder, L::Count::from(given))
                })
        }
        // The amount is how many of the cards the trigger is about.
        MatchedEvent::DiscardBatch { player, by, cards } => {
            let by_opponent = by.is_some_and(|by| s.opponents_of(player).contains(by));
            let caused = matches!(classified, ClassifiedTrigger::DiscardBatch)
                || by_opponent && matches!(classified, ClassifiedTrigger::DiscardedByOpponentBatch);
            if !caused || !whose(player) {
                return Ok(None);
            }
            let discarded = super::batches::discards_of(&subject, cards, &words());
            if discarded.is_empty() {
                None
            } else {
                let count = counted(s, discarded)?;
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
        MatchedEvent::LeavesGraveyard { object, to, .. } => {
            let ClassifiedTrigger::LeavesGraveyard { to_hand } = classified else {
                return Ok(None);
            };
            // "One or more cards" are matched together (`look_back`).
            if trigger.batched || (to_hand && to != Zone::Hand) {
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
            let aimed = Targeting {
                s,
                t,
                trigger,
                this,
                you,
                object,
                controller,
                spell,
                place,
            };
            targeted::targeted(&aimed, kind, of, &subject, &whose, &words)
        }
        MatchedEvent::PlayerTargeted { controller, .. } if !whose(controller) => None,
        MatchedEvent::PlayerTargeted { .. } => player_targeted::fires(&classified, you, e),
        MatchedEvent::PutOntoStack {
            controller,
            spell,
            place,
        } => {
            let ClassifiedTrigger::PutOntoStack = classified else {
                return Ok(None);
            };
            whose(controller).then(|| player_targeted::recorded(spell, controller, place))
        }
        MatchedEvent::TargetsChosen {
            player,
            spell,
            place,
            silent,
        } => {
            let ClassifiedTrigger::ChoosesTargets = classified else {
                return Ok(None);
            };
            let silenced = this.is_some_and(|slot| silent.contains(slot));
            (!silenced && whose(player)).then(|| player_targeted::recorded(spell, player, place))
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
            block,
        } => {
            let ClassifiedTrigger::Blocked(kind) = classified else {
                return Ok(None);
            };
            let pair = blocked::Pair {
                attacker,
                blocker,
                first_for_attacker,
                first_for_blocker,
                block,
            };
            blocked::blocked(&subject, kind, trigger.batched, pair, words)
        }
        MatchedEvent::Unblocked { attacker } => {
            let ClassifiedTrigger::Blocked(kind) = classified else {
                return Ok(None);
            };
            blocked::unblocked(&subject, kind, trigger, attacker, words)
        }
        MatchedEvent::CountersRemoved {
            object,
            kind,
            amount,
            by,
        } => blocked::counters_removed(&subject, &classified, object, (kind, amount), words)
            .filter(|_| trigger.whose == vellum_card::Players::EachPlayer || by.is_some_and(whose)),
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
        } => {
            let ClassifiedTrigger::ExcessDamage { combat_too } = classified else {
                return Ok(None);
            };
            ((!combat || combat_too) && subject.matches(object, words))
                .then(|| info((!trigger.batched).then_some(object), you, amount))
        }
        MatchedEvent::UntappedInStep { player, permanents } if whose(player) => {
            permanents::untapped_in_step(&subject, player, permanents, words)?
        }
        MatchedEvent::UntappedInStep { .. } => None,
        MatchedEvent::Attachment {
            attachment, host, ..
        } => permanents::attachment_changed(&subject, &classified, attachment, host, words),
        MatchedEvent::LifeGained { .. }
        | MatchedEvent::LifeLost { .. }
        | MatchedEvent::LifeLostExactly { .. }
        | MatchedEvent::LifeLostToEffect { .. }
        | MatchedEvent::DamagePrevented { .. }
        | MatchedEvent::PlayerLost { .. }
        | MatchedEvent::CountersGotten { .. }
        | MatchedEvent::CountersPut { .. }
        | MatchedEvent::CountersPutOnPlayer { .. }
        | MatchedEvent::Cycled { .. }
        | MatchedEvent::Crime { .. }
        | MatchedEvent::RingTempted { .. }
        | MatchedEvent::CoinFlip { .. }
        | MatchedEvent::DieRolled { .. }
        | MatchedEvent::DiceKept { .. }
        | MatchedEvent::Copied { .. }
        | MatchedEvent::Acted { .. }
        | MatchedEvent::TappedForMana { .. }
        | MatchedEvent::ManaAbilityResolved { .. }
        | MatchedEvent::ControlChanged { .. }
        | MatchedEvent::Played { .. }
        | MatchedEvent::FinalSagaChapter { .. }
        | MatchedEvent::PhasesIn { .. }
        | MatchedEvent::PhasesOut { .. }
        | MatchedEvent::BecomesRenowned { .. }
        | MatchedEvent::Fights { .. }
        | MatchedEvent::MillsBatch { .. }
        | MatchedEvent::VotingFinished { .. }
        | MatchedEvent::OpenedAttraction { .. }
        | MatchedEvent::Visited { .. }
        | MatchedEvent::VisitRoll { .. }
        | MatchedEvent::ClaimedPrize { .. } => {
            return other::fires_other(
                s, t, trigger, of, e, classified, &subject, you, &whose, &words,
            );
        }
    })
}

/// How many objects `objects` are, as the number a trigger's ability reads.
pub(super) fn counted<L: Layout>(
    s: &State<L>,
    objects: Bitboard<L::Slot>,
) -> Result<L::Count, Full> {
    L::Count::try_from_u64(s.each_token(objects).count()).ok_or_else(Full::here)
}
