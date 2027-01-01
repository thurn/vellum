//! Matches a declaration of attackers: "whenever [subject] attacks", "whenever [whose]
//! attack", "whenever you attack with three or more creatures", "whenever [subject] attacks
//! alone" or "and at least two other creatures attack", and "whenever [subject] and at least
//! one other creature [filter] attack".
//!
//! Implements: CR 506.5, CR 506.6, CR 508.3b, CR 508.3d, CR 508.3e, CR 702.83b, CR 702.105a, CR 702.149a

use crate::card::{Comparison, Filter, Players, Subject, Trigger, TriggerEvent, Words};
use vellum_card::{Declared, Node, Objects, Stat, StatValue};
use vellum_kernel::Number as _;
use vellum_kernel::filter::Evaluate as _;
use vellum_kernel::last_known::asks_of_attackers;
use vellum_kernel::listener::AttackTrigger;

use super::subject::MatchSubject;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::state::{
    AbilityRef, AttackTarget, ObjectRef, PendingTrigger, State, TriggerInfo, TriggeredAbility,
};
use crate::table::GameTable;

/// Whether `trigger`, an attack trigger of a source controlled by `you`, fires as `player`
/// declares `attackers`, and with what object, player and amount.
#[allow(clippy::too_many_arguments)]
pub(super) fn attack_trigger<L: Layout>(
    subject: &MatchSubject<L>,
    of: &AbilityRef<L, TriggeredAbility>,
    trigger: &Trigger,
    kind: AttackTrigger,
    you: Seat,
    player: Seat,
    attackers: Bitboard<L::Slot>,
    words: impl Fn() -> Words,
) -> Result<Option<TriggerInfo<L>>, Full> {
    let s = subject.state;
    let whose = |player: Seat| s.is_for(&trigger.whose, player, you);
    Ok(match kind {
        AttackTrigger::Attacks | AttackTrigger::AttacksBattle => {
            let host = match trigger.subject {
                Subject::AttachedTo => subject.attached_host(),
                // "This creature or enchanted creature": a permanent that is attached is no creature
                // that attacks (see CR 303.4d, and see CR 301.5c), so one of the two attacks at most.
                Subject::ThisOr(_) if trigger.subject.is_this_or_host() => {
                    let own = subject.source.filter(|&slot| attackers.contains(slot));
                    own.or_else(|| subject.attached_host())
                }
                // One creature: a filter that accepts one at most of each player's, as "your
                // Ring-bearer" does, or one attacker of a declaration that [`fire_each`] split.
                Subject::A(_) | Subject::Another(_) | Subject::ThisOr(_) => {
                    let words = words();
                    attackers
                        .filter(|slot| subject.matches_attacker(s.object_ref(slot), words))
                        .one_per_stack()
                        .sole()
                }
                Subject::This | Subject::AttackingYouOrYourPlaneswalkers | Subject::Carried(_) => {
                    subject.source
                }
            };
            let Some(slot) = host.filter(|&slot| attackers.contains(slot)) else {
                return Ok(None);
            };
            if !attacks_what_it_names(s, subject.table, (trigger, kind), of, slot) {
                return Ok(None);
            }
            // The player the creature attacks, or the controller of the planeswalker it attacks,
            // is recorded now for `vellum_card::Players::DefendingPlayer`: see CR 508.5, by which
            // that player stays "the player that creature was attacking before it was removed
            // from combat".
            let defending = defending(s, slot, you);
            let amount = super::attacked::counted(subject, of, you, attackers)?;
            Some(TriggerInfo::new(
                Some(s.object_ref(slot)),
                defending,
                amount,
            ))
        }
        // [CR 508.3d]: "An ability that reads 'Whenever [a player] attacks, . . .' triggers if
        // one or more creatures that player controls are declared as attackers." The number of
        // the subject's creatures declared is the trigger's amount, and a count the trigger asks
        // for ("whenever you attack with three or more creatures") is read now, as part of the
        // trigger event, so a creature removed from combat later changes nothing.
        //
        // [CR 508.3d]: https://yawgatog.com/resources/magic-rules/#R5083d
        AttackTrigger::PlayerAttacks(declared) if whose(player) => {
            let attackers = attacking_you(s, declared, (you, subject.source), attackers);
            let attacking = subject.count(attackers, &words());
            if attacking > 0 && declared.admits(attacking) {
                let count = if declared.is_at_players() {
                    super::attacked::players(subject, attackers, &words())?
                } else {
                    L::Count::try_from_u64(attacking).ok_or(Full::here())?
                };
                let ability = super::ability(subject.table, of);
                let about = player_it_is_about(s, ability, player, attackers);
                Some(TriggerInfo::new(None, about, count))
            } else {
                None
            }
        }
        // [CR 506.5]: "A creature attacks alone if it's the only creature declared as an
        // attacker during the declare attackers step." `attackers` are the creatures declared,
        // never one put onto the battlefield attacking (see CR 508.4), and this event is raised
        // once per declaration, so a later combat phase is matched again ([CR 702.83b]): "A
        // creature 'attacks alone' if it's the only creature declared as an attacker in a given
        // combat phase." A stack of tokens in one slot counts every token, so it never attacks
        // alone. Battalion's "this creature and at least two other creatures attack" counts the
        // same declaration.
        //
        // [CR 506.6]: "A creature attacks a player alone if it's declared as an attacker
        // attacking a player during the declare attackers step and no other creature is
        // declared as an attacker attacking that player." Such a trigger is handed each
        // player's attackers on their own, so the count of one is per player.
        //
        // [CR 506.6]: https://yawgatog.com/resources/magic-rules/#R5066
        //
        // [CR 506.5]: https://yawgatog.com/resources/magic-rules/#R5065
        // [CR 702.83b]: https://yawgatog.com/resources/magic-rules/#R70283b
        AttackTrigger::AttacksWith(declared)
            if whose(player) && declared.admits(s.each_token(attackers).count()) =>
        {
            let host = match trigger.subject {
                Subject::AttachedTo => subject.attached_host(),
                Subject::This => subject.source,
                // Only "attacks alone" names its creature by a filter (the card check refuses
                // another count), so the one creature declared is the one to match.
                Subject::A(_)
                | Subject::Another(_)
                | Subject::AttackingYouOrYourPlaneswalkers
                | Subject::Carried(_)
                | Subject::ThisOr(_) => {
                    let Some(slot) = attackers.one_per_stack().sole() else {
                        return Ok(None);
                    };
                    let object = s.object_ref(slot);
                    return Ok(subject.matches(object, words).then(|| {
                        TriggerInfo::new(Some(object), defending(s, slot, you), L::Count::ZERO)
                    }));
                }
            };
            host.filter(|&slot| attackers.contains(slot))
                .map(|slot| of_attacker(s, slot, you))
        }
        // [CR 702.149a]: "'Training' means 'Whenever this creature and at least one other
        // creature with power greater than this creature's power attack, put a +1/+1 counter on
        // this creature.'" Checked once as attackers are declared.
        //
        // [CR 702.149a]: https://yawgatog.com/resources/magic-rules/#R702149a
        AttackTrigger::AttacksWithOther(filter) if whose(player) => {
            let host = joint_attacker(trigger.subject, subject);
            host.filter(|&slot| {
                attackers.contains(slot)
                    && has_other_attacker(subject, slot, attackers, filter, you, &words)
            })
            .map(|slot| of_attacker(s, slot, you))
        }
        AttackTrigger::AttacksWithAtLeast(n, filter) if whose(player) => {
            joint_attacker(trigger.subject, subject)
                .filter(|&slot| {
                    attackers.contains(slot)
                        && matching_attackers(subject, attackers, filter, you, &words) >= n.into()
                })
                .map(|slot| of_attacker(s, slot, you))
        }
        AttackTrigger::AbilityTriggers
        | AttackTrigger::PlayerAttacks(_)
        | AttackTrigger::AttacksWith(_)
        | AttackTrigger::AttacksWithOther(_)
        | AttackTrigger::AttacksWithAtLeast(..) => None,
    })
}

/// The player that `ability`, triggering on a declaration by `player`, is about. "Whenever you attack a player,
/// goad target creature that player controls" is about the player its group of `attackers`
/// attacks, not the attacking player (see CR 508.5a). Every creature of the group attacks the same
/// one. An ability that names no such player triggers alike for each player attacked.
fn player_it_is_about<L: Layout>(
    s: &State<L>,
    ability: &vellum_card::Ability,
    player: Seat,
    attackers: Bitboard<L::Slot>,
) -> Seat {
    if !ability.names_the_attacked_player() {
        return player;
    }
    (attackers.min(|slot| slot))
        .and_then(|slot| s.defending_player(slot))
        .unwrap_or(player)
}

/// The defending player an ability of `you` that triggered on the attack of the creature in
/// `slot` records with it (see CR 508.5).
#[inline]
fn defending<L: Layout>(s: &State<L>, slot: L::Slot, you: Seat) -> Seat {
    s.defending_player(slot).unwrap_or(you)
}

/// What an ability of `you` that triggered on the attack of the creature in `slot` carries.
#[inline]
fn of_attacker<L: Layout>(s: &State<L>, slot: L::Slot, you: Seat) -> TriggerInfo<L> {
    TriggerInfo::new(
        Some(s.object_ref(slot)),
        defending(s, slot, you),
        L::Count::ZERO,
    )
}

/// The creatures of `attackers` that `declared` counts for an ability `you` control: every one,
/// or for "attack you" ([`Declared::at_you`]) those that attack that player, never a planeswalker
/// they control or a battle they protect ([CR 508.3b]): such an ability "triggers if one or more
/// creatures are declared as attackers attacking that player or permanent." For "attacks one or
/// more planeswalkers you control" ([`Declared::at_your_planeswalkers`]) they are those that
/// attack a planeswalker that player controls, and for "one or more of your opponents are
/// attacked" ([`Declared::at_your_opponents`]) those that attack an opponent of that player. For
/// "when you attack enchanted opponent ... or when they attack you" they are those of [`between`].
///
/// [CR 508.3b]: https://yawgatog.com/resources/magic-rules/#R5083b
#[inline]
fn attacking_you<L: Layout>(
    s: &State<L>,
    declared: Declared,
    (you, source): (Seat, Option<L::Slot>),
    attackers: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    if declared.is_at_you() {
        attackers.filter(|slot| s.object(slot).attack_target() == Some(AttackTarget::Player(you)))
    } else if declared.is_at_your_planeswalkers() {
        attackers.filter(|slot| {
            matches!(s.object(slot).attack_target(), Some(AttackTarget::Planeswalker(walker))
                if s.controller(walker) == you)
        })
    } else if declared.is_at_your_opponents() {
        attackers.filter(|slot| {
            matches!(s.object(slot).attack_target(), Some(AttackTarget::Player(attacked))
                if s.are_opponents(attacked, you))
        })
    } else if declared.is_between_you_and_enchanted() {
        between(s, you, source, attackers)
    } else if declared.is_at_players() {
        attackers.filter(|slot| {
            matches!(
                s.object(slot).attack_target(),
                Some(AttackTarget::Player(_))
            )
        })
    } else {
        attackers
    }
}

/// The creatures of `attackers` with which `you` or the player whom the Aura in `source` enchants
/// attacks the other of the two or a planeswalker that other controls
/// ([`Declared::between_you_and_enchanted`], see CR 508.3b). None once the Aura enchants nobody.
#[cold]
#[inline(never)]
fn between<L: Layout>(
    s: &State<L>,
    you: Seat,
    source: Option<L::Slot>,
    attackers: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let Some(enchanted) = source.and_then(|slot| s.object(slot).enchanted_player()) else {
        return Bitboard::EMPTY;
    };
    attackers.filter(|slot| {
        let attacked = match s.object(slot).attack_target() {
            Some(AttackTarget::Player(player)) => player,
            Some(AttackTarget::Planeswalker(walker)) => s.controller(walker),
            _ => return false,
        };
        let attacking = s.controller(slot);
        (attacking == you && attacked == enchanted) || (attacking == enchanted && attacked == you)
    })
}

/// Has `pending` carry the attackers its ability names ([`carry_attackers`]), and says whether its
/// intervening "if" holds, which may ask about them: "if two or more of those creatures are
/// attacking you" (see [CR 603.4]). An ability whose condition fails doesn't trigger, so the group
/// it would have carried is forgotten.
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
#[cold]
#[inline(never)]
pub(super) fn holds_of_attackers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    counted: (&Trigger, Declared),
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
) -> Result<bool, Full> {
    carry_attackers(s, t, counted, pending, e, words)?;
    let ability = super::ability(t, &pending.of);
    let holds = crate::interpret::condition_holds_through(s, t, pending, ability, words);
    if !holds {
        s.forget_unnamed_carried_objects();
    }
    Ok(holds)
}

/// Evaluates triggers whose carried group must be populated before checking an intervening "if"
/// condition (see [CR 603.4]): declared-attacker batches (`PlayerAttacks`) and simultaneous
/// combat-damage-to-opponents batches (`OpponentsHitTogether`).
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
pub(super) fn holds_precarried<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
) -> Result<Option<bool>, Full> {
    if let TriggerEvent::PlayerAttacks(declared) = trigger.event {
        return holds_of_attackers(s, t, (trigger, declared), pending, e, words).map(Some);
    }
    if trigger.event != TriggerEvent::OpponentsHitTogether {
        return Ok(None);
    }
    if let &MatchedEvent::CombatDamageToPlayersTogether { sources } = e {
        let ability = super::ability(t, &pending.of);
        if names_carried(ability) {
            pending.info = if asks_of_attackers(ability) {
                s.carry_entrants(pending.info, sources)?
            } else {
                s.carry(pending.info, sources)?
            };
        }
    }
    let ability = super::ability(t, &pending.of);
    let holds = crate::interpret::condition_holds_through(s, t, pending, ability, words);
    if !holds {
        s.forget_unnamed_carried_objects();
    }
    Ok(Some(holds))
}

/// Has `pending`, an ability that triggered as `e` declared attackers, carry the creatures its
/// trigger counted if its effect names them: "whenever one or more creatures attack you, those
/// creatures get -1/-0" ([`Objects::Carried`]). They stay the ones declared, whatever becomes of
/// them, and one that has left the battlefield since is not found (see [CR 400.7]).
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
#[cold]
#[inline(never)]
fn carry_attackers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (trigger, declared): (&Trigger, Declared),
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
) -> Result<(), Full> {
    let &MatchedEvent::Attack { attackers, .. } = e else {
        return Ok(());
    };
    let of = &pending.of;
    let ability = super::ability(t, of);
    let names_the_attacked = ability.names_the_attacked_player();
    if !names_carried(ability) {
        // "Defending player" is found by an attacker the trigger recorded, as for a trigger on one
        // creature's attack. Which of the group it is makes no difference.
        if names_the_attacked && names_defending_player(ability) {
            pending.info.object = attackers.min(|slot| slot).map(|slot| s.object_ref(slot));
        }
        return Ok(());
    }
    let asks = asks_of_attackers(ability);
    let source = of.source.map(|source| source.slot);
    let you = of.controller.seat();
    let words = words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)));
    let subject = MatchSubject {
        state: s,
        table: t,
        subject: &trigger.subject,
        source,
        controller: you,
    };
    let counted = attacking_you(s, declared, (you, source), attackers)
        .filter(|slot| subject.matches_attacker(s.object_ref(slot), words));
    let attacked = pending.info.player();
    pending.info = if asks {
        // "If any of those creatures have power equal to the chosen number", asked again as the
        // ability resolves, reads one that has left as it last existed (see CR 608.2h).
        s.carry_entrants(pending.info, counted)?
    } else {
        s.carry(pending.info, counted)?
    };
    // The group takes the place of the player in what the ability carries.
    if names_the_attacked && pending.info.carries_group() {
        s.carry_player(pending.info, attacked)?;
    }
    Ok(())
}

/// Whether `ability` says "defending player".
fn names_defending_player(ability: &vellum_card::Ability) -> bool {
    let mut named = false;
    ability.walk(&mut |node| {
        named |= matches!(node, Node::Players(Players::DefendingPlayer));
    });
    named
}

/// Whether the effect of `ability` names the objects its trigger left it.
pub(super) fn names_carried(ability: &vellum_card::Ability) -> bool {
    let mut named = false;
    ability.walk(&mut |node| {
        named |= matches!(
            node,
            Node::Objects(Objects::Carried | Objects::CarriedYouControl)
        );
    });
    named
}

/// Has `pending`, a "whenever one or more creatures you control deal combat damage to a player"
/// ability that triggered on `e`, carry the creatures its trigger counted if its effect names them:
/// "you may return one of them to its owner's hand" ([`Objects::Carried`]). One that has left the
/// battlefield is not found (see CR 400.7).
#[cold]
#[inline(never)]
pub(super) fn carry_dealers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    pending: &mut PendingTrigger<L>,
    e: &MatchedEvent<L>,
    words: Option<Words>,
) -> Result<(), Full> {
    let &MatchedEvent::CombatDamageBatch { sources, .. } = e else {
        return Ok(());
    };
    let of = &pending.of;
    if !names_carried(super::ability(t, of)) {
        return Ok(());
    }
    let source = of.source.map(|source| source.slot);
    let words = words.unwrap_or_else(|| source.map_or(Words::NONE, |slot| s.words_of(slot)));
    let subject = MatchSubject {
        state: s,
        table: t,
        subject: &trigger.subject,
        source,
        controller: of.controller.seat(),
    };
    let dealers = sources.filter(|slot| {
        s.permanent_at(slot).is_some() && subject.matches_source(s.object_ref(slot), || words)
    });
    pending.info = s.carry(pending.info, dealers)?;
    Ok(())
}

/// Whether `trigger` is "whenever a creature you control attacks": about any attacker that a
/// filter accepts, so that a declaration of several is several occurrences of its event.
#[inline]
pub(super) fn each_attacker(trigger: &Trigger) -> bool {
    matches!(
        trigger.event,
        TriggerEvent::Attacks | TriggerEvent::AttacksBattle
    ) && match &trigger.subject {
        Subject::A(filter) => !filter.at_most_one_each(),
        Subject::Another(_) => true,
        // "This creature or another creature you control", but not "this creature or enchanted
        // creature", of which only one can attack.
        Subject::ThisOr(_) => !trigger.subject.is_this_or_host(),
        Subject::This
        | Subject::AttachedTo
        | Subject::AttackingYouOrYourPlaneswalkers
        | Subject::Carried(_) => false,
    }
}

/// Matches a declaration of several attackers against a trigger about each of them
/// ([`each_attacker`]), one attacker at a time ([CR 603.2c]): "An ability triggers only once
/// each time its trigger event occurs. However, it can trigger repeatedly if one event contains
/// multiple occurrences." The attackers are taken in battlefield order, so the triggers wait
/// in the same order every run.
///
/// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
#[cold]
#[inline(never)]
pub(super) fn fire_each<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    (player, attackers): (Seat, Bitboard<L::Slot>),
    words: Option<Words>,
    granter: Option<ObjectRef<L>>,
) -> Result<(), Full> {
    for index in 0..s.battlefield().len() {
        let attacker = s.battlefield()[index];
        if attackers.contains(attacker) {
            let one = MatchedEvent::Attack {
                player,
                attackers: Bitboard::single(attacker),
            };
            super::fire_granted(s, t, trigger, of, &one, words, granter)?;
        }
    }
    Ok(())
}

/// Matches a declaration of attackers against a trigger that counts them separately for each
/// player attacked ([`Declared::per_player`]), and for each planeswalker attacked if it says so
/// ([`Declared::per_planeswalker`]), or for each planeswalker alone ([CR 508.3e]): "triggers if one or more creatures the first
/// player controls are declared as attackers attacking the second player." The players come in seat
/// order and the planeswalkers in battlefield order, so the triggers wait in the same order every
/// run.
///
/// [CR 508.3e]: https://yawgatog.com/resources/magic-rules/#R5083e
#[cold]
#[inline(never)]
pub(super) fn fire_each_defender<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (trigger, declared): (&Trigger, Declared),
    of: AbilityRef<L, TriggeredAbility>,
    (player, attackers): (Seat, Bitboard<L::Slot>),
    words: Option<Words>,
) -> Result<(), Full> {
    each_group(s, declared, &of.clone(), attackers, &mut |s, group| {
        fire_group(s, t, trigger, of, (player, group), words)
    })
}

/// What is done with each group of attackers ([`each_group`]).
type VisitGroup<'a, L> =
    &'a mut dyn FnMut(&mut State<L>, Bitboard<<L as Layout>::Slot>) -> Result<(), Full>;

/// Calls `visit` with the attackers of each player, and of each planeswalker, that `declared`
/// counts apart for the ability `of`. A group may be empty.
fn each_group<L: Layout>(
    s: &mut State<L>,
    declared: Declared,
    of: &AbilityRef<L, TriggeredAbility>,
    attackers: Bitboard<L::Slot>,
    visit: VisitGroup<'_, L>,
) -> Result<(), Full> {
    let players = if declared.is_at_an_opponent() {
        s.opponents_of(of.controller.seat())
    } else if declared.is_at_enchanted_player() {
        // "Whenever enchanted player is attacked": the player the Aura is attached to now (see
        // CR 303.4b).
        (of.source
            .and_then(|aura| s.object(aura.slot).enchanted_player()))
        .map_or(PlayerSet::NOBODY, PlayerSet::only)
    } else if declared.per_player() {
        s.players()
    } else {
        PlayerSet::NOBODY
    };
    for defender in players.in_seat_order() {
        let group = attackers.filter(|slot| match s.object(slot).attack_target() {
            Some(AttackTarget::Player(attacked)) => attacked == defender,
            Some(AttackTarget::Planeswalker(walker)) => {
                declared.is_with_planeswalkers() && s.controller(walker) == defender
            }
            Some(
                AttackTarget::Battle(_)
                | AttackTarget::Removed
                | AttackTarget::RemovedPlaneswalker(_),
            )
            | None => false,
        });
        visit(s, group)?;
    }
    if !declared.per_planeswalker() {
        return Ok(());
    }
    for index in 0..s.battlefield().len() {
        let walker = s.battlefield()[index];
        let group = attackers.filter(|slot| {
            matches!(s.object(slot).attack_target(),
                Some(AttackTarget::Planeswalker(attacked)) if attacked == walker)
        });
        visit(s, group)?;
    }
    Ok(())
}

/// The triggers that a declaration of attackers makes of `of`, a delayed ability whose trigger
/// counts the attackers of each defender apart: "until your next turn, whenever one or more
/// creatures attack one of your opponents, those creatures get +2/+2". One for each group that
/// its trigger accepts, carrying the creatures of that group if its effect names them, in the
/// order [`fire_each_defender`] takes them.
#[cold]
#[inline(never)]
pub(super) fn delayed_groups<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    (trigger, declared): (&Trigger, Declared),
    of: AbilityRef<L, TriggeredAbility>,
    (player, attackers): (Seat, Bitboard<L::Slot>),
) -> Result<Vec<PendingTrigger<L>>, Full> {
    let mut made = Vec::new();
    each_group(s, declared, &of.clone(), attackers, &mut |s, group| {
        let attack = MatchedEvent::Attack {
            player,
            attackers: group,
        };
        let mut of = of;
        if group.is_empty() {
            return Ok(());
        }
        if let Some(info) = super::fires(s, t, trigger, &mut of, &attack, None)? {
            let mut pending = PendingTrigger {
                of,
                info,
                words: None,
                batch: Default::default(),
            };
            carry_attackers(s, t, (trigger, declared), &mut pending, &attack, None)?;
            made.push(pending);
        }
        Ok(())
    })?;
    Ok(made)
}

/// Matches `group`, the attackers of one player or planeswalker, if there are any.
fn fire_group<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    trigger: &Trigger,
    of: AbilityRef<L, TriggeredAbility>,
    (player, group): (Seat, Bitboard<L::Slot>),
    words: Option<Words>,
) -> Result<(), Full> {
    if group.is_empty() {
        return Ok(());
    }
    let attack = MatchedEvent::Attack {
        player,
        attackers: group,
    };
    super::fire_through(s, t, trigger, of, &attack, words)
}

/// Whether `attacker` is attacking a battle, whoever controls or protects it (see CR 508.3a).
#[cold]
#[inline(never)]
fn attacks_a_battle<L: Layout>(s: &State<L>, attacker: L::Slot) -> bool {
    matches!(
        s.object(attacker).attack_target(),
        Some(AttackTarget::Battle(_))
    )
}

/// Whether `attacker` is attacking what `trigger`, of the ability `of`, says it attacks: a battle, a
/// player it names, or with neither said anything.
#[inline]
pub(super) fn attacks_what_it_names<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (trigger, kind): (&Trigger, AttackTrigger),
    of: &AbilityRef<L, TriggeredAbility>,
    attacker: L::Slot,
) -> bool {
    (!matches!(kind, AttackTrigger::AttacksBattle) || attacks_a_battle(s, attacker))
        && (trigger.whose == Players::EachPlayer
            || attacks_whom_it_names(s, t, attacker, &trigger.whose, of))
}

/// Whether `attacker` is attacking a player that `whose` names, for the attack trigger `of` that
/// names one. CR 702.105a: "'Dethrone' means 'Whenever this creature attacks the player with the
/// most life or tied for most life, put a +1/+1 counter on this creature.'" Attacking a planeswalker
/// or battle never matches.
#[inline]
fn attacks_whom_it_names<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    whose: &Players,
    of: &AbilityRef<L, TriggeredAbility>,
) -> bool {
    if *whose == Players::MostLife {
        attacks_most_life(s, attacker)
    } else if matches!(whose, Players::Who(..)) {
        attacks_a_player_who(s, t, attacker, whose, of)
    } else if *whose == Players::Enchanted {
        attacks_enchanted_player(s, attacker, of)
    } else {
        attacks_one_of(s, attacker, whose, of.controller.seat())
    }
}

/// Whether `attacker` is attacking the player that the source of `of`, an Aura, is attached to as
/// attackers are declared (see [CR 303.4b]): "The object or player an Aura is attached to is called
/// enchanted." Attacking a planeswalker or battle never matches (see CR 508.3a).
///
/// [CR 303.4b]: https://yawgatog.com/resources/magic-rules/#R3034b
#[cold]
#[inline(never)]
fn attacks_enchanted_player<L: Layout>(
    s: &State<L>,
    attacker: L::Slot,
    of: &AbilityRef<L, TriggeredAbility>,
) -> bool {
    let enchanted = (of.source).and_then(|aura| s.object(aura.slot).enchanted_player());
    matches!(
        s.object(attacker).attack_target(),
        Some(AttackTarget::Player(target)) if enchanted == Some(target)
    )
}

/// Whether `attacker` is attacking a player that `whose`, a [`Players::Who`], describes as attackers
/// are declared: "Whenever equipped creature attacks the monarch". A player who becomes the monarch
/// once the attack is declared was not attacked as the monarch (see [CR 603.2]): "Whenever a game
/// event or game state matches a triggered ability's trigger event, that ability automatically
/// triggers."
///
/// [CR 603.2]: https://yawgatog.com/resources/magic-rules/#R6032
#[cold]
#[inline(never)]
fn attacks_a_player_who<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    whose: &Players,
    of: &AbilityRef<L, TriggeredAbility>,
) -> bool {
    matches!(
        s.object(attacker).attack_target(),
        Some(AttackTarget::Player(target))
            if crate::interpret::players_named(s, t, of, *whose).contains(target)
    )
}

/// Whether `attacker` is attacking a player (not a planeswalker or battle) who has the most
/// life or is tied for most life among all players in the game (CR 702.105a).
#[cold]
#[inline(never)]
fn attacks_most_life<L: Layout>(s: &State<L>, attacker: L::Slot) -> bool {
    let Some(AttackTarget::Player(target)) = s.object(attacker).attack_target() else {
        return false;
    };
    let target_life = s.player(target).life().to_i64();
    s.players()
        .in_seat_order()
        .all(|p| s.player(p).life().to_i64() <= target_life)
}

/// Whether `attacker` is attacking a player `whose` names for `you`, the controller of the
/// ability: "Whenever a creature attacks you", "whenever this creature attacks an opponent". See
/// CR 508.3a: "'Whenever [a creature] attacks [a player, planeswalker, or battle], . . .'
/// triggers if that creature is declared as an attacker attacking that player or permanent." A
/// creature attacking a planeswalker the player controls or a battle they protect is none.
#[cold]
#[inline(never)]
pub(super) fn attacks_one_of<L: Layout>(
    s: &State<L>,
    attacker: L::Slot,
    whose: &Players,
    you: Seat,
) -> bool {
    matches!(
        s.object(attacker).attack_target(),
        Some(AttackTarget::Player(target)) if s.is_for(whose, target, you)
    )
}

/// The creature that "whenever [subject] and ... attack" is about: the one the ability's source is
/// attached to, or the source itself.
fn joint_attacker<L: Layout>(whose: Subject, subject: &MatchSubject<L>) -> Option<L::Slot> {
    match whose {
        Subject::AttachedTo => subject.attached_host(),
        Subject::This
        | Subject::A(_)
        | Subject::Another(_)
        | Subject::AttackingYouOrYourPlaneswalkers
        | Subject::Carried(_)
        | Subject::ThisOr(_) => subject.source,
    }
}

/// How many of the creatures declared as `attackers` match `filter`, for "whenever [this] and at
/// least one Human attack", among which the subject itself may be
/// (see [CR 508.3a]): "An ability that reads “Whenever [a creature] attacks, . . .” triggers if that
/// creature is declared as an attacker."
///
/// [CR 508.3a]: https://yawgatog.com/resources/magic-rules/#R5083a
fn matching_attackers<L: Layout>(
    subject: &MatchSubject<L>,
    attackers: Bitboard<L::Slot>,
    filter: &Filter,
    you: Seat,
    words: &impl Fn() -> Words,
) -> u64 {
    let (s, words) = (subject.state, words());
    s.each_token(attackers.filter(|it| filter.matches(s, subject.table, it, you, &words)))
        .count()
}

/// Whether `host` is attacking a player and one of `others` is attacking a different one, each
/// as it was declared (see [CR 508.1b]): the active player "announces which player,
/// planeswalker, or battle each of the chosen creatures is attacking." An attacker of a
/// planeswalker or a battle attacks no player (see CR 508.3a), and with one opponent the two
/// players never differ.
///
/// [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
#[cold]
#[inline(never)]
fn attacks_another_player<L: Layout>(
    s: &State<L>,
    host: L::Slot,
    others: Bitboard<L::Slot>,
) -> bool {
    let Some(AttackTarget::Player(mine)) = s.object(host).attack_target() else {
        return false;
    };
    others.any(|other| {
        matches!(
            s.object(other).attack_target(),
            Some(AttackTarget::Player(theirs)) if theirs != mine
        )
    })
}

/// Whether at least one declared attacker other than `host` passes `filter`, with `host`'s
/// power as [`StatValue::SourcePower`] when `filter` reads it.
#[cold]
#[inline(never)]
fn has_other_attacker<L: Layout>(
    subject: &MatchSubject<L>,
    host: L::Slot,
    attackers: Bitboard<L::Slot>,
    filter: &Filter,
    you: Seat,
    words: &impl Fn() -> Words,
) -> bool {
    let s = subject.state;
    let mut others = attackers;
    if s.each_token(Bitboard::single(host)).count() <= 1 {
        others.remove(host);
    }
    if others.is_empty() {
        return false;
    }
    // "Attack different players" compares two attackers, so only this matcher, which knows
    // both, answers it.
    if let Filter::AttackingAnotherPlayerThan(Objects::This) = filter {
        return attacks_another_player(s, host, others);
    }
    let words = words();
    if filter.reads_source_power() {
        let host_power = s.derived(host).power.to_i64();
        if let Ok(x) = u32::try_from(host_power) {
            return others.any(|other| filter.matches_x(s, subject.table, other, you, &words, x));
        }
        // Negative source power (see CR 107.1b): `matches_x` takes `u32`, so compare directly for
        // training's "power greater than this creature's power".
        if *filter == Filter::stat(Stat::Power, Comparison::MoreThan, StatValue::SourcePower) {
            return others.any(|other| s.derived(other).power.to_i64() > host_power);
        }
        return false;
    }
    others.any(|other| filter.matches(s, subject.table, other, you, &words))
}
