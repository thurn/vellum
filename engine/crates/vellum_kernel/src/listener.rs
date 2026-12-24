//! Listeners: a game's triggered abilities, each under the kind of event it listens to
//! (architecture §6.4), and the triggers the engine has no code to match.
//!
//! A [`Trigger`] is a product of an event, a subject and players, and says more than the
//! engine matches. What it matches is said here, in one place: [`listens_to`] gives a
//! trigger's kind or refuses it, and a game's card table is built only from triggers it
//! gives a kind ([`crate::table::TableError::Trigger`]). The rules' matcher then reads a
//! subject with no case for what was refused, and the players through
//! [`crate::filter::is_for`].
//!
//! Implements: none. Indexes supported triggers for the rules to match.

use vellum_card::{
    Ability, AbilityIx, AbilityKind, Act, CardDef, CopyChange, DamageTaker, Face, FaceIx, Filter,
    Governed, Limit, Objects, Players, Replaced, Rewrite, Subject, Trigger, TriggerEvent, Zone,
    ZoneSet,
};

use vellum_card::trigger::CastNumber;

use crate::event::{EventKind, Listens};
use crate::filter::reads;
use crate::rule_changes::RuleKind;

mod classify;
pub use classify::{
    AttackTrigger, BlockedTrigger, CastTrigger, ClassifiedTrigger, DamageTrigger, EntersTrigger,
    EventlessTrigger, StepTrigger, TargetedTrigger, Toward,
};

/// One triggered ability of a card of the game, under the kind of event it listens to.
#[derive(Clone, Copy, Debug)]
pub struct Listener {
    /// The kind of event it listens to.
    pub kind: EventKind,
    pub face: FaceIx,
    pub ability: AbilityIx,
    pub trigger: &'static Trigger,
    /// The zones its ability works in ([`Ability::zones`]).
    pub zones: ZoneSet,
}

/// The zones other than the battlefield in which the engine matches a triggered ability: the
/// public ones an object of a player is in, where its card is known
/// (see [CR 400.2](https://yawgatog.com/resources/magic-rules/#R4002)): "Graveyard, battlefield,
/// stack, exile, ante, and command are public zones." A card in a library or a hand may yet
/// be dealt anew among its owner's hidden cards, so no ability is matched there.
pub const AWAY: ZoneSet = ZoneSet::GRAVEYARD
    .union(ZoneSet::of(Zone::Exile))
    .union(ZoneSet::STACK);

/// Why the engine cannot match a trigger: the part of it no code reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmatched {
    /// Its event is not matched against that subject: an object other than the one the
    /// ability is on dealing damage, the object itself being cast or
    /// discarded, a subject for an event that is about no object, or a mana value compared
    /// with an amount ([`vellum_card::StatValue::Amount`]) for anything but a spell being cast.
    Subject,
    /// Its event is not matched for those players: any but "you", "each opponent" and "each
    /// player", or any but "each player" for an event no player does.
    Whose,
    /// It is delayed and waits for an event other than the beginning of a step or phase, or
    /// its own source leaving the battlefield.
    Delayed,
    /// A cast number was set on another kind of event, is zero, or counts the spells a filter
    /// accepts where the trigger has none.
    CastNumber,
    /// It works in a zone the engine matches no ability in ([`AWAY`]): a library or a hand.
    Zone,
    /// It says "for the first time each turn" of an event whose first time the engine does
    /// not record ([`Trigger::takes_first_time`]).
    FirstTime,
}

/// What a kind of event is about, as the engine matches it.
enum About {
    /// One object, matched only as the object the ability is on.
    This,
    /// One object or a set of them, matched by a filter.
    Filtered,
    /// One object, matched either way: an ability that looks back in time at the
    /// permanents leaving the battlefield sees each of them, its own permanent among them,
    /// and an ability that triggers on a permanent entering sees each one that enters, its
    /// own permanent or another its filter accepts, as "Whenever a land you control enters"
    /// does.
    Either,
    /// No object.
    Nothing,
}

/// The kind of event a trigger listens to, or why the engine cannot match it. A delayed trigger
/// listens to none (`None`): it waits in the state, not in the table, for the beginning of a step,
/// for its source to leave the battlefield, as Animate Dead's "When this Aura leaves the
/// battlefield", or for another event that names no source permanent, as "until your next turn,
/// whenever a creature attacks you" (see [CR 603.7]): "An effect may create a delayed triggered
/// ability that can do something at a later time."
///
/// [CR 603.7]: https://yawgatog.com/resources/magic-rules/#R6037
///
/// A spell's own "when you cast this spell" is matched where the ability works on the stack
/// (see [CR 113.6k]): "A trigger condition that can't trigger from the battlefield functions in all
/// zones it can trigger from."
///
/// [CR 113.6k]: https://yawgatog.com/resources/magic-rules/#R1136k
#[allow(clippy::too_many_lines)] // One arm per trigger event, subject and player.
pub fn listens_to(trigger: &Trigger, zones: ZoneSet) -> Result<Option<EventKind>, Unmatched> {
    if trigger.next_turn
        && !(trigger.delayed
            && !trigger.exact_turn
            && matches!(trigger.event, TriggerEvent::Step(_))
            && matches!(trigger.whose, Players::EachPlayer | Players::You))
    {
        return Err(Unmatched::Delayed);
    }
    if let Some(number) = trigger.cast_number
        && (!matches!(trigger.event, TriggerEvent::Casts)
            || match number {
                CastNumber::InTurn(n) | CastNumber::ByCaster(n) => n == 0,
                // The count is of the spells the filter accepts, so there is one.
                CastNumber::ByCasterMatching(n) => {
                    n == 0 || !matches!(trigger.subject, Subject::A(_))
                }
            })
    {
        return Err(Unmatched::CastNumber);
    }
    let classified = match ClassifiedTrigger::classify(trigger.event) {
        Ok(ClassifiedTrigger::Discard) if trigger.batched => ClassifiedTrigger::DiscardBatch,
        Ok(classified) => classified,
        // Miracle's triggered ability waits for no event: the draw that reveals the card from
        // its owner's hand makes it trigger (see CR 702.94a), so no object listens for it.
        Err(EventlessTrigger::Miracle) if zones == ZoneSet::of(Zone::Hand) => return Ok(None),
        Err(EventlessTrigger::Miracle) => return Err(Unmatched::Zone),
        // A reflexive ability waits for no event: the instruction that names it makes it
        // trigger (see CR 603.12), so no object listens for it.
        Err(EventlessTrigger::Reflexive) if trigger.delayed => return Ok(None),
        Err(EventlessTrigger::Reflexive) => return Err(Unmatched::Delayed),
        // A room ability waits for no event: venturing moves the venture marker into its room
        // and makes it trigger (see CR 309.4c), so no object listens for it.
        Err(EventlessTrigger::Room) => return Ok(None),
    };
    let kind = classified.kind();
    let (about, has_player) = match classified {
        ClassifiedTrigger::Enters(EntersTrigger::Enters | EntersTrigger::EntersFrom(_) | EntersTrigger::EntersUntapped)
        | ClassifiedTrigger::TurnedFaceUp
        // The permanent tapped or untapped, any player's.
        | ClassifiedTrigger::Tapped
        | ClassifiedTrigger::Untapped
        // Each blocking pair is an event of its own, so a filter may say which attacker.
        | ClassifiedTrigger::Blocked(_) => (About::Either, false),
        // The player who controls the permanent as it leaves: of "one or more" of them, and of the
        // one a delayed ability carries, "when it dies under your control this turn".
        ClassifiedTrigger::Dies | ClassifiedTrigger::Leaves | ClassifiedTrigger::DiesOrExiled => (
            About::Either,
            trigger.batched || matches!(trigger.subject, Subject::Carried(_)),
        ),
        ClassifiedTrigger::Attack(AttackTrigger::AbilityTriggers) => (About::Filtered, false),
        ClassifiedTrigger::Attack(AttackTrigger::Attacks)
        | ClassifiedTrigger::Block
        | ClassifiedTrigger::CountersRemoved(_)
        // The source; under a permanent recipient, the permanent dealt the damage.
        | ClassifiedTrigger::Damage(DamageTrigger::Source {
            to: Toward::Anything | Toward::Permanent,
            ..
        })
        | ClassifiedTrigger::DealsTotal { .. }
        | ClassifiedTrigger::ClassLevel(_)
        | ClassifiedTrigger::BecomesMonstrous
        // The face with the ability is the one up after the event, so only "this" is matched.
        | ClassifiedTrigger::Enters(EntersTrigger::EntersOrTransforms)
        | ClassifiedTrigger::Transformed => (About::This, false),
        // A land played enters the battlefield (see CR 305.1): the matcher reads why it moved.
        ClassifiedTrigger::Enters(EntersTrigger::PlaysLand)
        | ClassifiedTrigger::Attack(AttackTrigger::PlayerAttacks(_))
        | ClassifiedTrigger::Tokens
        | ClassifiedTrigger::Cast(_)
        | ClassifiedTrigger::Discard
        | ClassifiedTrigger::CombatDamageBatch
        // The spell cast or copied, and its caster or copier.
        | ClassifiedTrigger::CastOrCopy
        // The land or the spell, and who played it.
        | ClassifiedTrigger::PlaysFrom(_) => (About::Filtered, true),
        // The player who acts.
        ClassifiedTrigger::Acted(acts) if acts.of_players() => (About::Nothing, true),
        // Nobody acts as day and night change.
        ClassifiedTrigger::Acted(acts) if acts.has(Act::DayNightChanges) => (About::Nothing, false),
        // The permanent sacrificed, this one or any the filter accepts, and the player who
        // sacrificed it: it is matched as it leaves, looking back (see CR 603.10a), as "dies".
        ClassifiedTrigger::Sacrificed
        | ClassifiedTrigger::Damage(
            DamageTrigger::Source {
                to: Toward::Player | Toward::PlayerOrPlaneswalker,
                ..
            },
        )
        | ClassifiedTrigger::PutIntoGraveyard { .. }
        | ClassifiedTrigger::LeavesGraveyard
        | ClassifiedTrigger::Targeted(_)
        // The exploiting creature, and the exploit ability's controller.
        | ClassifiedTrigger::Exploits
        // The cycled card, "this card" or another, and the cycler.
        | ClassifiedTrigger::Cycled
        // The creature declared, "this creature", "equipped creature" or the one a filter
        // accepts when it attacks alone, and the attacking player.
        | ClassifiedTrigger::Attack(AttackTrigger::AttacksWith(_))
        // The creature that crews or saddles, or the Vehicle or Mount crewed or saddled, and
        // the player who activated the crew or saddle ability.
        | ClassifiedTrigger::Acted(_)
        // The permanent tapped for mana and the player who activated the mana ability.
        | ClassifiedTrigger::TappedForMana
        // The permanent, and the player who gained control of it.
        | ClassifiedTrigger::ControlChanged { .. }
        // The permanent counters are put on, and the player who puts them.
        | ClassifiedTrigger::CountersPut(_) => (About::Either, true),
        // The player who spent mana to cast a spell and crossed the expend threshold.
        ClassifiedTrigger::Expended(_)
        | ClassifiedTrigger::Step(_)
        | ClassifiedTrigger::Draw(_)
        | ClassifiedTrigger::DesignationTaken(_)
        | ClassifiedTrigger::LifeGained
        | ClassifiedTrigger::LifeLost
        | ClassifiedTrigger::PlayerLost
        // The criminal.
        | ClassifiedTrigger::Crime
        // The player who discarded one or more cards.
        | ClassifiedTrigger::DiscardBatch
        // The player the Ring tempted.
        | ClassifiedTrigger::RingTempted => (About::Nothing, true),
        ClassifiedTrigger::State(_) => (About::Nothing, false),
        // The permanent dealt damage, any player's; the player dealt damage; the source that
        // dealt damage to the player.
        ClassifiedTrigger::DealtDamage { to, .. } => match to {
            DamageTaker::Permanent => (About::Either, false),
            DamageTaker::Player => (About::Nothing, true),
            DamageTaker::PlayerBySource => (About::Filtered, true),
        },
        ClassifiedTrigger::Chapter { .. } if zones == ZoneSet::BATTLEFIELD => (About::This, false),
        ClassifiedTrigger::Chapter { .. } => return Err(Unmatched::Zone),
        ClassifiedTrigger::Mutated
        | ClassifiedTrigger::Attack(AttackTrigger::AttacksWithOther(_)) => (About::This, true),
    };
    if !AWAY.union(ZoneSet::BATTLEFIELD).includes(zones) {
        return Err(Unmatched::Zone);
    }
    if matches!(trigger.subject, Subject::AttachedTo) && zones != ZoneSet::BATTLEFIELD {
        return Err(Unmatched::Zone);
    }
    let cast_on_the_stack = trigger.event.is_cast() && zones.contains(Zone::Stack);
    let subject = match (about, trigger.subject) {
        (About::Either, Subject::Carried(_))
            if trigger.delayed
                && matches!(
                    kind,
                    EventKind::Dies | EventKind::Leaves | EventKind::ControlChanged
                ) =>
        {
            Ok(())
        }
        // A delayed ability matched against each attacker of a declaration in turn, in the
        // delayed-trigger store (`vellum_rules`' `delayed_triggers`).
        (
            About::This,
            Subject::A(_) | Subject::Another(_) | Subject::AttackingYouOrYourPlaneswalkers,
        ) if trigger.delayed && kind == EventKind::Attack => Ok(()),
        (About::Filtered, Subject::This) if cast_on_the_stack => Ok(()),
        // "Whenever a creature you control attacks": once for each attacker the filter accepts
        // (see CR 603.2c). "Whenever your Ring-bearer attacks" accepts one at most.
        (About::This, Subject::A(_) | Subject::Another(_))
            if matches!(
                classified,
                ClassifiedTrigger::Attack(AttackTrigger::Attacks)
            ) =>
        {
            Ok(())
        }
        (About::This | About::Either, Subject::AttachedTo)
            if !matches!(
                kind,
                EventKind::Chapter | EventKind::ClassLevel | EventKind::BecomesMonstrous
            ) =>
        {
            Ok(())
        }
        (About::This | About::Either, Subject::This)
        | (About::Either, Subject::ThisOr(_))
        | (About::Filtered | About::Either, Subject::A(_) | Subject::Another(_))
        | (About::Nothing, Subject::A(Filter::Any)) => Ok(()),
        (About::Filtered | About::Nothing, Subject::This)
        | (About::This | About::Nothing, Subject::A(_) | Subject::Another(_))
        | (About::This | About::Filtered | About::Nothing, Subject::ThisOr(_))
        | (
            _,
            Subject::AttachedTo | Subject::Carried(_) | Subject::AttackingYouOrYourPlaneswalkers,
        ) => Err(Unmatched::Subject),
    };
    let whose = match trigger.whose {
        Players::EachPlayer => Ok(()),
        Players::Enchanted
            if kind == EventKind::Step && !trigger.delayed && zones == ZoneSet::BATTLEFIELD =>
        {
            Ok(())
        }
        // "When the chosen player loses the game": the player a permanent remembers choosing.
        Players::Chosen
            if kind == EventKind::PlayerLost
                && !trigger.delayed
                && zones == ZoneSet::BATTLEFIELD =>
        {
            Ok(())
        }
        Players::MostLife
            if matches!(
                classified,
                ClassifiedTrigger::Attack(AttackTrigger::Attacks)
            ) && !trigger.delayed =>
        {
            Ok(())
        }
        ref players if has_player && reads(players) => Ok(()),
        Players::You
        | Players::EachOpponent
        | Players::Target(_)
        | Players::ControllerOf(_)
        | Players::OwnerOf(_)
        | Players::Enchanted
        | Players::ThatPlayer
        | Players::DefendingPlayer
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::SubgameNonwinners
        | Players::Unable
        | Players::EachOther(_) => Err(Unmatched::Whose),
    };
    subject.and(whose)?;
    if let TriggerEvent::ControlChanges { ref from } = trigger.event
        && !reads(from)
    {
        return Err(Unmatched::Whose);
    }
    // Only the matcher of a cast reads the amount a spell's mana value is compared with
    // (`vellum_rules`' trigger matcher, [`vellum_card::StatValue::Amount`]) and passes the
    // source a spell's targets are compared with ([`vellum_card::Filter::Targets`]).
    if let Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) = trigger.subject
        && (filter.reads_amount().is_some() || filter.reads_spell_targets())
        && kind != EventKind::Cast
    {
        return Err(Unmatched::Subject);
    }
    if trigger.delayed {
        delayed(trigger, kind)
    } else {
        Ok(Some(kind))
    }
}

/// Where a delayed trigger whose event is of `kind` waits: in the state (`None`), for a step's
/// beginning or its source's leaving, which their own paths match, or for another event, which
/// is offered to the delayed-trigger store as it happens (`vellum_rules`' `trigger`).
fn delayed(trigger: &Trigger, kind: EventKind) -> Result<Option<EventKind>, Unmatched> {
    let once = trigger.until.is_none();
    match kind {
        EventKind::Step if once && !matches!(trigger.event, TriggerEvent::FirstStep(_)) => Ok(None),
        EventKind::Dies | EventKind::Leaves if matches!(trigger.subject, Subject::Carried(_)) => {
            Ok(None)
        }
        // "When you lose control of that Equipment this turn": the delayed-trigger store
        // compares the permanent with the one the ability carries.
        EventKind::ControlChanged if once && matches!(trigger.subject, Subject::Carried(_)) => {
            Ok(None)
        }
        EventKind::Leaves
            if once
                && trigger.event == TriggerEvent::Leaves
                && matches!(trigger.subject, Subject::This) =>
        {
            Ok(None)
        }
        // "Whenever a creature dies this turn": offered each permanent as it leaves, before it
        // moves (see CR 603.10a).
        EventKind::Dies | EventKind::Leaves
            if !once && !trigger.batched && matches!(trigger.subject, Subject::A(_)) =>
        {
            Ok(None)
        }
        // Other events are offered to the delayed-trigger store as they happen, matched as a
        // permanent's ability is but with no source permanent to name ("this").
        EventKind::Enters
        | EventKind::Attack
        | EventKind::Block
        | EventKind::Damage
        | EventKind::Tokens
        | EventKind::Cast
        | EventKind::Discard
        | EventKind::Draw
        | EventKind::Targeted
        | EventKind::TurnedFaceUp
        | EventKind::DesignationTaken
        | EventKind::CombatDamageBatch
        | EventKind::Acted
            if !matches!(trigger.subject, Subject::This | Subject::AttachedTo) =>
        {
            Ok(None)
        }
        EventKind::Enters
        | EventKind::Attack
        | EventKind::Block
        | EventKind::Damage
        | EventKind::Tokens
        | EventKind::Cast
        | EventKind::Discard
        | EventKind::Draw
        | EventKind::Targeted
        | EventKind::TurnedFaceUp
        | EventKind::DesignationTaken
        | EventKind::CombatDamageBatch
        | EventKind::Step
        | EventKind::Leaves
        | EventKind::Dies
        | EventKind::State
        | EventKind::Mutated
        | EventKind::Chapter
        | EventKind::ClassLevel
        | EventKind::BecomesMonstrous
        | EventKind::PutIntoGraveyard
        | EventKind::LeavesGraveyard
        | EventKind::Blocked
        | EventKind::CountersRemoved
        | EventKind::DealtDamage
        | EventKind::Tapped
        | EventKind::Untapped
        | EventKind::LifeGained
        | EventKind::LifeLost
        | EventKind::PlayerLost
        | EventKind::Sacrificed
        | EventKind::Cycled
        | EventKind::CountersPut
        | EventKind::Crime
        | EventKind::SpellCopied
        | EventKind::Transformed
        | EventKind::RingTempted
        | EventKind::Acted
        | EventKind::TappedForMana
        | EventKind::DealtTotal
        | EventKind::DiscardBatch
        | EventKind::ControlChanged
        | EventKind::Played => Err(Unmatched::Delayed),
    }
}

/// The listeners of a card's faces, and the events the game must produce for its
/// delayed triggers and for its abilities that are matched against an event of a kind other
/// than the one they are indexed under. Delayed abilities wait in state (see CR 603.7); they do not
/// belong in the index of abilities that work in a zone.
pub(crate) fn of(def: &CardDef) -> Result<(Vec<Listener>, Listens), Unmatched> {
    let mut listeners = Vec::new();
    let mut delayed_events = Listens::NONE;
    for (face, at) in def.face_ixs().zip(def.faces) {
        for (index, ability) in at.abilities.iter().enumerate() {
            let Some(trigger) = ability.trigger() else {
                continue;
            };
            // See CR 603.2: "Whenever a game event or game state matches a triggered
            // ability’s trigger event, that ability automatically triggers." Both events
            // put the same ability on the stack.
            for trigger in trigger.events() {
                first_time(ability, trigger)?;
                if let Some(kind) = listens_to(trigger, ability.zones())? {
                    // An "enters or transforms into" ability is indexed under entries, and the
                    // game must also produce the transform events it is matched against.
                    if trigger.event == TriggerEvent::EntersOrTransformsInto {
                        delayed_events |= Listens::event(EventKind::Transformed);
                    }
                    let index = u8::try_from(index).expect("a face of at most 64 abilities");
                    listeners.push(Listener {
                        kind,
                        face,
                        ability: AbilityIx::new(index),
                        trigger,
                        zones: ability.zones(),
                    });
                } else if trigger.delayed && trigger.event == TriggerEvent::CombatDamageBatch {
                    // Combat only emits damage batches in games with a subscriber.
                    delayed_events |= Listens::event(EventKind::CombatDamageBatch);
                } else if matches!(trigger.event, TriggerEvent::ControlChanges { .. }) {
                    // Control changes are looked for only in games with a subscriber.
                    delayed_events |= Listens::event(EventKind::ControlChanged);
                } else if trigger.delayed && matches!(trigger.event, TriggerEvent::Acts(_)) {
                    // The rules raise acts only in a game with a card that listens for them.
                    delayed_events |= Listens::event(EventKind::Acted);
                }
            }
        }
    }
    Ok((listeners, delayed_events))
}

/// The grants of `face` that a copy exception of it gives ([`CopyChange::Has`]): read as part of
/// a copy's copiable values (see [CR 707.9a]), not through what a continuous effect grants.
///
/// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
pub(crate) fn given_by_exception(face: &Face, grant: usize) -> bool {
    (face.excepts.iter())
        .flat_map(|exception| exception.0)
        .any(|change| matches!(*change, CopyChange::Has(ix) if ix.index() == grant))
}

/// The kinds of event the triggered abilities that the copy exceptions of `def` give listen
/// to ([`given_by_exception`]), matched for each permanent whose copiable values carry the
/// exception (`vellum_rules`' `trigger`), and the first of them the engine cannot match.
pub(crate) fn given(def: &CardDef) -> Result<Listens, Unmatched> {
    let mut kinds = Listens::NONE;
    for face in def.faces {
        for (i, ability) in face.grants.iter().enumerate() {
            let Some(trigger) = ability.trigger() else {
                continue;
            };
            if !given_by_exception(face, i) {
                continue;
            }
            first_time(ability, trigger)?;
            if let Some(kind) = listens_to(trigger, ability.zones())? {
                kinds |= Listens::event(kind);
            }
        }
    }
    Ok(kinds)
}

/// Refuses "for the first time each turn" on a trigger the engine keeps no first time for.
fn first_time(ability: &Ability, trigger: &Trigger) -> Result<(), Unmatched> {
    let refused = ability.limit() == Limit::FirstTimeEachTurn && !trigger.takes_first_time();
    if refused {
        Err(Unmatched::FirstTime)
    } else {
        Ok(())
    }
}

/// Whether `ability` is a static ability that changes what activating abilities costs, as
/// "This Equipment's equip abilities cost {2} less to activate." does. A copy exception may
/// give one (see [CR 707.9a]): it is kept with the permanent's granted abilities
/// ([`crate::State::copy_grants`]), whose rule changes are read with the permanent's own.
///
/// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
pub(crate) fn changes_ability_costs(ability: &Ability) -> bool {
    ability.kind() == AbilityKind::Static
        && ability
            .rule()
            .is_some_and(|rule| matches!(rule.what, vellum_card::Governed::AbilityCosts(_)))
}

/// Whether the engine finds `ability` wherever it says it works (see [CR 113.6b]): "An ability
/// that states which zones it functions in functions only from those zones." A triggered
/// ability is matched on the battlefield and in the zones of [`AWAY`] ([`listens_to`]).
/// Priority decisions find activated abilities on the battlefield and in hands, graveyards,
/// and exile, and a card's own permissions in its graveyard. Casting reads a spell's own
/// cost changes and mana spending prohibition on the stack, and priority its split second. A search finds the casting permissions
/// of cards in the library. The mana solver finds a mana ability that exiles its card from its
/// owner's hand ([`crate::table::is_hand_mana`]) in the payer's hand. Other abilities are found
/// in the usual zone for their kind.
///
/// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
pub fn found_where_it_works(ability: &Ability) -> bool {
    const ACTIVATION_ZONES: ZoneSet = ZoneSet::BATTLEFIELD
        .union(ZoneSet::of(Zone::Hand))
        .union(ZoneSet::GRAVEYARD)
        .union(ZoneSet::EXILE);
    match ability.kind() {
        AbilityKind::Triggered => true,
        AbilityKind::Activated => {
            let zones = ability.zones();
            !zones.is_empty() && ACTIVATION_ZONES.includes(zones)
        }
        AbilityKind::Static => {
            ability.works_where_its_kind_does()
                || (ability.permits_cast_while_searching()
                    && ability.zones() == ZoneSet::of(Zone::Library))
                || ((ability.is_escape()
                    || ability.self_cast_zone() == Some(Zone::Graveyard)
                    || ability.self_play_zone() == Some(Zone::Graveyard)
                    || ability.self_cast_using().is_some())
                    && ability.zones() == ZoneSet::GRAVEYARD)
                // A spell's own change to what it costs is read of its face as its cost is
                // determined, when it is on the stack (see CR 601.2a).
                // Priority reads a spell's split second while it is on the stack (see
                // CR 702.61a).
                || (ability.zones() == ZoneSet::STACK
                    && (ability.forbids_spending_mana()
                        || ability.is_split_second()
                        || ability.rule().is_some_and(|rule| {
                            matches!(rule.what, Governed::SpellCosts { .. })
                        })))
                // A companion ability works outside the game, which is no zone: the rules read
                // it of the sideboard's cards before the game begins.
                || (ability.companion_condition().is_some() && ability.zones().is_empty())
                // An action from an opening hand works in no zone either: the rules read it of
                // the cards in the opening hands, once, before the first turn (see CR 103.6).
                || (ability.acts_from_opening_hand() && ability.zones().is_empty())
                // A keyword that lets a card be one of two commanders works before a Commander
                // game begins (see CR 702.124a), so in no zone of a game of two.
                || (ability.commander_keyword_of().is_some() && ability.zones().is_empty())
                // How many copies a deck may hold matters only before a game (see CR 100.2a).
                || (ability.is_any_number_in_deck() && ability.zones().is_empty())
                // Casting reads a splice ability of the cards in the caster's hand (see
                // CR 702.47a).
                || (ability.splice().is_some() && ability.zones() == ZoneSet::of(Zone::Hand))
        }
        AbilityKind::Mana => {
            ability.works_where_its_kind_does() || crate::table::is_hand_mana(ability)
        }
        // A discard reads madness of the card it moves from a hand (see CR 702.35a), and a
        // move reads the moving card's own replacement of its move, "from anywhere", in every
        // zone it says it works in (see CR 113.6b).
        AbilityKind::Replacement => {
            ability.works_where_its_kind_does()
                || (ability.is_madness() && ability.zones() == ZoneSet::of(Zone::Hand))
                || (ability.replaces_own_move() && !ability.zones().is_empty())
        }
        AbilityKind::Spell | AbilityKind::ManaChange => ability.works_where_its_kind_does(),
    }
}

/// The kind of event a triggered ability that another object grants to a permanent listens
/// to, if the engine matches it as a granted one (`vellum_rules`' `trigger`): one that works on
/// the battlefield and listens to an event matched against each permanent as the event happens
/// (see [CR 603.2]): "Whenever a game event or game state matches a triggered ability's trigger
/// event, that ability automatically triggers." Every matcher of such an event walks the rows
/// of the table of grants as well as the faces' own abilities (`vellum_rules`' `visit_kind`),
/// so an ability that an object gains (see [CR 113.2c]): "An object may also be granted
/// additional abilities by a spell or ability.") triggers as a printed one does.
///
/// A trigger that looks back in time, "dies", "leaves the battlefield" or "is sacrificed", is
/// matched against the permanents of the event just before they leave (see [CR 603.10a]),
/// while the table of grants still says what each was granted (`vellum_rules`'
/// `look_back_granted`). Of those, one about "one or more" of them is matched on a path of its
/// own that reads only a face's own abilities, and so is a sacrifice of anything but the
/// permanent with the ability, and exploit, which shares the sacrifice's kind: each is
/// refused. So are the abilities only an object's own rules text has (a state trigger, a
/// chapter ability, a Class level, a mutation, becoming monstrous), and a counter removed,
/// which is matched in exile for suspend, where no grant applies. The kinds that other
/// paths raise (an act, a mana ability's tap, a batch of discards) are accepted, because each
/// of those paths walks the table of grants too.
///
/// [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
/// [CR 603.2]: https://yawgatog.com/resources/magic-rules/#R6032
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
pub fn granted_kind(ability: &Ability) -> Option<EventKind> {
    let trigger = ability.trigger()?;
    if ability.zones() != ZoneSet::BATTLEFIELD {
        return None;
    }
    match listens_to(trigger, ability.zones()) {
        Ok(Some(
            kind @ (EventKind::Enters
            | EventKind::Attack
            | EventKind::Block
            | EventKind::Damage
            | EventKind::Step
            | EventKind::Tokens
            | EventKind::Cast
            | EventKind::Discard
            | EventKind::Draw
            | EventKind::Targeted
            | EventKind::TurnedFaceUp
            | EventKind::Blocked
            | EventKind::Acted
            | EventKind::DealtDamage
            | EventKind::Tapped
            | EventKind::Untapped
            | EventKind::LifeGained
            | EventKind::LifeLost
            | EventKind::PlayerLost
            | EventKind::CountersPut
            | EventKind::Crime
            | EventKind::SpellCopied
            | EventKind::Cycled
            | EventKind::CombatDamageBatch
            | EventKind::PutIntoGraveyard
            | EventKind::LeavesGraveyard
            | EventKind::Transformed
            | EventKind::RingTempted
            | EventKind::DesignationTaken
            | EventKind::DealtTotal
            | EventKind::DiscardBatch
            | EventKind::TappedForMana
            | EventKind::ControlChanged
            | EventKind::Played),
        )) => Some(kind),
        Ok(Some(kind @ (EventKind::Dies | EventKind::Leaves))) if !trigger.batched => Some(kind),
        Ok(Some(kind @ EventKind::Sacrificed))
            if trigger.event == TriggerEvent::Sacrifices
                && matches!(trigger.subject, Subject::This)
                && !trigger.batched =>
        {
            Some(kind)
        }
        Ok(
            Some(
                EventKind::Dies
                | EventKind::Leaves
                | EventKind::Sacrificed
                | EventKind::State
                | EventKind::Mutated
                | EventKind::Chapter
                | EventKind::ClassLevel
                | EventKind::BecomesMonstrous
                | EventKind::CountersRemoved,
            )
            | None,
        )
        | Err(_) => None,
    }
}

/// Whether the engine reads `ability` when another object grants it to a permanent
/// (see [CR 613.1f]): "Layer 6: Ability-adding effects, keyword counters, ability-removing
/// effects, and effects that say an object can't have an ability are applied." An activated
/// ability, a plain mana ability (`table::is_simple`), one with a mana price
/// (`table::is_granted_with_mana_price`) or one whose mana is restricted
/// (`table::is_restricted_grant`) is offered from the abilities the permanent has ([`crate::State::abilities`]), a static ability's continuous effect is
/// applied by the layers, and a triggered ability of [`granted_kind`] is matched from the rows
/// of the table of grants each permanent has. Every other kind is found only through what the
/// card table records of each face's own abilities, so a granted one would silently do
/// nothing: another triggered ability is matched only from the listeners of the faces' own
/// abilities ([`of`]), and a replacement effect or a rule change only through the faces'
/// replacement and rule masks. Two of those are read of the permanent instead: the choice of
/// an additional counter as it enters, and a rule about itself that the rules read of the
/// permanent.
///
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
pub fn read_when_granted(ability: &Ability) -> bool {
    match ability.kind() {
        AbilityKind::Activated => ability.works_where_its_kind_does(),
        AbilityKind::Static if ability.rule().is_some() => rule_of_its_own(ability),
        // A granted effect on objects in every zone would leave the battlefield's layers for
        // reads the kernel makes from the face of the permanent with it (`crate::query::zone_characteristics`),
        // and the granted one is on no face.
        // Toxic is read from the abilities a creature has (`crate::State::abilities`) as its
        // combat damage is dealt. See CR 702.164c: "Combat damage dealt to a player by a
        // creature with toxic causes that creature's controller to give the player a number of
        // poison counters equal to that creature's total toxic value, in addition to the
        // damage's other results."
        AbilityKind::Static if ability.toxic_value().is_some() => true,
        AbilityKind::Static => {
            ability
                .layer()
                .is_some_and(|spec| !matches!(spec.affected, vellum_card::Objects::Everywhere(_)))
                && ability.replacement().is_none()
        }
        // An Aura's enchant ability is what its spell ability targets. See CR 702.5a:
        // "The enchant ability restricts what an Aura spell can target and what an Aura can
        // enchant." The rules read the enchant abilities an Aura has through the query of its
        // abilities (`State::abilities`), as Animate Dead gains "enchant creature put onto the
        // battlefield with this Aura".
        AbilityKind::Spell => !ability.targets().is_empty(),
        AbilityKind::Mana => {
            crate::table::is_simple(ability)
                || crate::table::is_granted_with_mana_price(ability)
                || crate::table::is_restricted_grant(ability)
        }
        AbilityKind::Triggered => granted_kind(ability).is_some(),
        // Riot, and any other "you may have this enter with an additional counter", is found
        // among the abilities the entering permanent would have on the battlefield (see
        // CR 614.12).
        AbilityKind::Replacement => ability.replacement().is_some_and(|r| {
            matches!(
                (r.replaces, r.rewrite),
                (Replaced::ThisEnters, Rewrite::MayAddCounter { .. })
            )
        }),
        AbilityKind::ManaChange => false,
    }
}

/// Whether `ability` is a static ability that only changes a combat rule for the creature with
/// it, as "This creature attacks each combat if able." does, or keeps its permanent from being
/// sacrificed. The declarations of attackers and blockers, and whatever sacrifices a permanent,
/// read such a rule from the abilities the permanent has, granted ones among them (the rules'
/// `object_rules`).
fn rule_of_its_own(ability: &Ability) -> bool {
    let of_this = ability.rule().is_some_and(|rule| {
        rule.what.about() == Some(Objects::This)
            && RuleKind::of(rule).is_ok_and(|kind| {
                kind == RuleKind::CantBeSacrificed
                    || RuleKind::OF_A_CREATURE_IN_COMBAT.contains(&kind)
            })
    });
    of_this && ability.layer().is_none() && ability.replacement().is_none()
}

#[cfg(test)]
mod tests;
