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
    Ability, AbilityIx, CardDef, ChosenKind, CopyChange, DamageTaker, Face, FaceIx, Filter, Limit,
    Players, Subject, Trigger, TriggerEvent, Zone, ZoneSet,
};

use crate::event::{EventKind, Listens};
use crate::filter::reads;

mod about;
use about::{About, watched};
mod classified;
mod classify;
mod delayed;
use delayed::delayed;
mod eventless;
pub use classified::ClassifiedTrigger;
pub use classify::{
    AttackTrigger, BlockedTrigger, CastTrigger, DamageTrigger, EntersTrigger, EventlessTrigger,
    StepTrigger, TargetedTrigger, Toward,
};
mod exile_grants;
pub use exile_grants::exiled_kind;
pub(crate) use exile_grants::{gained as gained_in_exile, given_in_exile};
mod granted;
mod groups;
mod raised;
pub use granted::granted_kind;
mod namesakes;
mod places;
pub use places::found_where_it_works;
mod when_copied;
pub(crate) use when_copied::{changes_ability_costs, exempts_legend_rule};
pub use when_copied::{enters_with_fixed_counters, kept_with_grants};
mod when_granted;
pub use when_granted::{
    changes_player_rules, read_when_granted, replaces_another_event, replaces_for_itself,
    replaces_own_damage, replaces_own_death, replaces_own_leaving,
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
    .union(ZoneSet::of(Zone::Command))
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
    /// player", or any but "each player" for an event no player does. A few events are also
    /// matched for the player the ability's Aura enchants, and a step for the controller of what
    /// the source is attached to.
    Whose,
    /// It is delayed and waits for an event that the delayed-trigger store does not match, such as
    /// its source becoming monstrous.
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
        && (!matches!(
            trigger.event,
            TriggerEvent::Casts | TriggerEvent::CastsOrCopies
        ) || number.number() == 0
            // The count is of the spells the filter accepts, so there is one.
            || number.counts_matching()
                && !matches!(trigger.subject, Subject::A(_)))
    {
        return Err(Unmatched::CastNumber);
    }
    let classified = match ClassifiedTrigger::of(trigger) {
        Ok(classified) => classified,
        Err(eventless) => {
            eventless::check(eventless, trigger, zones)?;
            return Ok(None);
        }
    };
    let kind = classified.kind();
    let (about, has_player) = watched(classified, trigger, zones)?;
    if !AWAY.union(ZoneSet::BATTLEFIELD).includes(zones) {
        return Err(Unmatched::Zone);
    }
    if matches!(trigger.subject, Subject::AttachedTo) && zones != ZoneSet::BATTLEFIELD {
        return Err(Unmatched::Zone);
    }
    let cast_on_the_stack = trigger.event.is_cast() && zones.contains(Zone::Stack);
    let subject = match (about, trigger.subject) {
        // The delayed-trigger store compares the carried object with the source or the recipient
        // of each damage event, each attacker, or each attacker no creature blocks, for the
        // stated duration (see CR 603.7b).
        (About::This | About::Either, Subject::Carried(_))
            if trigger.delayed
                && trigger.until.is_some()
                && (matches!(
                    kind,
                    EventKind::Damage
                        | EventKind::DealtDamage
                        | EventKind::DealtTotal
                        | EventKind::Attack
                ) || delayed::watches_one_unblocked(trigger)) =>
        {
            Ok(())
        }
        // "When that creature becomes blocked this turn": the delayed-trigger store compares the
        // attacker of each blocking pair with the creature the ability carries.
        (_, Subject::Carried(_)) if delayed::watches_one_blocked(trigger) => Ok(()),
        (About::Either, Subject::Carried(_))
            if trigger.delayed
                && matches!(
                    kind,
                    EventKind::Dies | EventKind::Leaves | EventKind::ControlChanged
                ) =>
        {
            Ok(())
        }
        // "Whenever you play a land or cast a spell this way": the delayed-trigger store compares
        // the land or the spell with the cards the ability carries. "When you play a card this
        // way" is the same event, once.
        (About::Filtered, Subject::Carried(_)) if trigger.delayed && kind == EventKind::Played => {
            Ok(())
        }
        // "For as long as that Attraction is on the battlefield, whenever you visit it": the
        // delayed-trigger store compares the Attraction visited with the one the ability carries.
        (About::Either, Subject::Carried(_))
            if trigger.delayed
                && trigger.until.is_some()
                && matches!(classified, ClassifiedTrigger::Visited) =>
        {
            Ok(())
        }
        // A delayed ability matched against each attacker of a declaration in turn, in the
        // delayed-trigger store (`vellum_rules`' `delayed_triggers`).
        (
            About::This,
            Subject::A(_) | Subject::Another(_) | Subject::AttackingYouOrYourPlaneswalkers,
        ) if trigger.delayed
            && matches!(kind, EventKind::Attack | EventKind::DiscardedByOpponent) =>
        {
            Ok(())
        }
        (About::Filtered, Subject::This) if cast_on_the_stack => Ok(()),
        // "When this is put into exile from the battlefield": the matcher of what is put into
        // exile reads the leaving permanent as the subject (Urza's Sylex).
        (_, Subject::This)
            if matches!(
                classified,
                ClassifiedTrigger::PutIntoExile { from } if from == ZoneSet::BATTLEFIELD
            ) =>
        {
            Ok(())
        }
        // "Whenever a source you control deals noncombat damage to a creature", "whenever a creature
        // you control with deathtouch deals damage to a planeswalker": one event for each source
        // and permanent, in combat or not, matched against the source.
        (About::This, Subject::A(_) | Subject::Another(_))
            if to_a_permanent_from_any_source(trigger) =>
        {
            Ok(())
        }
        // "Whenever a creature you control attacks": once for each attacker the filter accepts
        // (see CR 603.2c). "Whenever your Ring-bearer attacks" accepts one at most.
        (About::This, Subject::A(_) | Subject::Another(_))
            if matches!(
                classified,
                ClassifiedTrigger::Attack(AttackTrigger::Attacks | AttackTrigger::AttacksBattle)
            ) =>
        {
            Ok(())
        }
        // "This creature or another attacks", "you attack with this creature and/or your commander".
        (About::This | About::Filtered, Subject::ThisOr(_))
            if matches!(
                classified,
                ClassifiedTrigger::Attack(AttackTrigger::Attacks | AttackTrigger::PlayerAttacks(_))
            ) && !trigger.delayed =>
        {
            Ok(())
        }
        (About::This | About::Either, Subject::AttachedTo)
            if !matches!(
                kind,
                EventKind::Chapter
                    | EventKind::ClassLevel
                    | EventKind::BecomesMonstrous
                    | EventKind::BecomesPlotted
                    | EventKind::DiscardedByOpponent
                    | EventKind::FinalSagaChapter
            ) =>
        {
            Ok(())
        }
        // "When you discard this card": the card's own ability, found where the discard put it.
        (About::Filtered, Subject::This)
            if matches!(classified, ClassifiedTrigger::Discard)
                && ZoneSet::GRAVEYARD.union(ZoneSet::EXILE).includes(zones) =>
        {
            Ok(())
        }
        (About::This | About::Either, Subject::This)
        | (About::Either, Subject::ThisOr(_))
        | (About::Filtered | About::Either, Subject::A(_) | Subject::Another(_))
        | (About::Nothing, Subject::A(Filter::Any)) => Ok(()),
        // "An ability that targets a creature or player": the ability has no object, and its
        // targets are read from the stack.
        (About::Nothing, Subject::A(Filter::Targets { .. })) if kind == EventKind::Acted => Ok(()),
        // "Whenever a player mills one or more creature cards": the cards are read as they are
        // milled, for each player who milled.
        (About::Nothing, Subject::A(_)) if trigger.is_of_some_cards_milled() => Ok(()),
        // "For each artifact and creature they controlled": a delayed trigger on a player losing
        // snapshots their matching permanents before they leave the game (see CR 800.4a).
        (About::Nothing, Subject::A(_)) if kind == EventKind::PlayerLost && trigger.delayed => {
            Ok(())
        }
        // "At the beginning of the end step of enchanted creature's controller, destroy that
        // creature": the step has no object, so the ability keeps what its source is attached to.
        (About::Nothing, Subject::AttachedTo)
            if matches!(trigger.event, TriggerEvent::Step(_)) && !trigger.delayed =>
        {
            Ok(())
        }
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
        // "Whenever you remove a time counter": the player who removed it, whom the removal names.
        Players::You
            if matches!(
                classified,
                ClassifiedTrigger::CountersRemoved(_) | ClassifiedTrigger::LastCounterRemoved(_)
            ) =>
        {
            Ok(())
        }
        // "At the beginning of enchanted player's upkeep", "whenever enchanted player is dealt
        // damage", "whenever enchanted player casts a spell", "whenever enchanted opponent draws a
        // card": the player the Aura with the ability is attached to.
        Players::Enchanted
            if matches!(
                classified,
                ClassifiedTrigger::Step(_)
                    | ClassifiedTrigger::Cast(_)
                    | ClassifiedTrigger::CastOrCopy
                    | ClassifiedTrigger::Copy
                    | ClassifiedTrigger::Draw(_)
                    // "When enchanted player loses the game": matched before that player leaves, while
                    // the Aura is still attached to them.
                    | ClassifiedTrigger::PlayerLost
                    // "Whenever a creature attacks enchanted player": the player attacked, as below.
                    | ClassifiedTrigger::Attack(AttackTrigger::Attacks)
                    | ClassifiedTrigger::DealtDamage {
                        to: DamageTaker::Player | DamageTaker::PlayerBySource,
                        ..
                    }
            ) && !trigger.delayed
                && zones == ZoneSet::BATTLEFIELD =>
        {
            Ok(())
        }
        // "Whenever a creature enchanted player controls dies": whoever controlled each permanent
        // as it died (see CR 603.10a). "One or more" together names no player.
        Players::Enchanted
            if matches!(classified, ClassifiedTrigger::Dies)
                && !trigger.batched
                && !trigger.delayed
                && zones == ZoneSet::BATTLEFIELD =>
        {
            Ok(())
        }
        // "Whenever a creature enchanted player controls enters", "a land an opponent controls": the
        // player who controls each permanent as it enters, whom the ability carries as "that player".
        // An entry of "one or more" together names no player.
        Players::Enchanted | Players::EachOpponent
            if matches!(classified, ClassifiedTrigger::Enters(EntersTrigger::Enters))
                && !trigger.batched
                && !trigger.delayed
                && zones == ZoneSet::BATTLEFIELD =>
        {
            Ok(())
        }
        // "Whenever damage is dealt to one of the chosen players": the two a permanent remembers
        // choosing.
        Players::OneOfChosen
            if matches!(
                classified,
                ClassifiedTrigger::DealtDamage {
                    to: DamageTaker::Player,
                    ..
                }
            ) && !trigger.delayed
                && !trigger.batched
                && zones == ZoneSet::BATTLEFIELD =>
        {
            Ok(())
        }
        // "At the beginning of the upkeep of enchanted creature's controller": whoever controls,
        // as the step begins, what the permanent with the ability is attached to. And "at the
        // beginning of the monarch's end step" (see CR 603.2): the monarch as the step begins.
        Players::ControllerOf(vellum_card::Objects::AttachedTo) | Players::Monarch
            if matches!(classified, ClassifiedTrigger::Step(_))
                && !trigger.delayed
                && zones == ZoneSet::BATTLEFIELD =>
        {
            Ok(())
        }
        // "Whenever a creature you control deals combat damage to that player this turn": the
        // delayed-trigger store compares the player with the one the ability carries.
        Players::ThatPlayer
            if kind == EventKind::Damage
                && has_player
                && trigger.delayed
                && trigger.until.is_some() =>
        {
            Ok(())
        }
        // "When this permanent deals damage to the player who cast [this spell]": the matcher of
        // granted abilities compares the player with the one the grant keeps.
        Players::ThatPlayer if trigger.is_about_the_caster() && zones == ZoneSet::BATTLEFIELD => {
            Ok(())
        }
        // "Whenever a creature deals combat damage to its owner": the matcher compares the player
        // with the owner of the damage's source.
        Players::OwnerOf(vellum_card::Objects::TriggeredOn)
            if has_player && trigger.damages_sources_owner() =>
        {
            Ok(())
        }
        // "At the beginning of that player's next end step": the delayed-trigger store compares the
        // active player with the one the ability carries, or with the owner of the one object it does.
        Players::ThatPlayer | Players::OwnerOf(vellum_card::Objects::Carried)
            if matches!(trigger.event, TriggerEvent::Step(_))
                && trigger.delayed
                && trigger.until.is_none() =>
        {
            Ok(())
        }
        // "When that player next casts a spell", or "until the end of [that player]'s next turn, ...
        // whenever they cast a spell": the delayed-trigger store compares the caster with the one the
        // ability carries.
        Players::ThatPlayer
            if trigger.event == TriggerEvent::Casts
                && trigger.delayed
                && matches!(
                    trigger.until,
                    None | Some(
                        vellum_card::Duration::EndOfTurn
                            | vellum_card::Duration::EndOfTheirNextTurn
                    )
                ) =>
        {
            Ok(())
        }
        // "For as long as they have a [kind] counter, when they lose the game": the delayed-trigger
        // store compares the departing player with the one the ability carries.
        Players::ThatPlayer
            if trigger.event == TriggerEvent::PlayerLoses
                && trigger.delayed
                && matches!(
                    trigger.until,
                    Some(vellum_card::Duration::WhilePlayerHas(_))
                ) =>
        {
            Ok(())
        }
        // "At the beginning of each of that player's upkeeps, if that card is exiled": the
        // delayed-trigger store compares the active player with the one the ability carries.
        Players::ThatPlayer
            if matches!(classified, ClassifiedTrigger::Step(_))
                && trigger.delayed
                && trigger.until == Some(vellum_card::Duration::WhileAnyCarriedExiled) =>
        {
            Ok(())
        }
        // "When the chosen player loses the game" or "At the beginning of the chosen player's
        // [step or phase]": the player a permanent remembers choosing.
        Players::Chosen
            if (kind == EventKind::PlayerLost
                || matches!(classified, ClassifiedTrigger::Step(_)))
                && !trigger.delayed
                && zones == ZoneSet::BATTLEFIELD =>
        {
            Ok(())
        }
        // "Whenever a creature attacks you", "attacks an opponent" and dethrone's "attacks the
        // player with the most life": the player attacked, whom the matcher finds as attackers
        // are declared (see CR 508.3a).
        Players::You
        | Players::EachOpponent
        | Players::MostLife
        | Players::NotedInDraft(_)
        | Players::Who(..)
            if matches!(
                classified,
                ClassifiedTrigger::Attack(AttackTrigger::Attacks)
            ) =>
        {
            Ok(())
        }
        // "Attacks a player and isn't blocked", or "one or more ... attack you and aren't blocked".
        Players::You | Players::EachOpponent
            if trigger.event == TriggerEvent::AttacksAndIsntBlocked
                && !trigger.delayed
                && trigger.batched == (trigger.whose == Players::You) =>
        {
            Ok(())
        }
        // "When this creature enters from your graveyard" / "Whenever a creature enters from your
        // graveyard": the owner of the zone it entered from (see CR 400.3).
        ref players
            if matches!(
                classified,
                ClassifiedTrigger::Enters(EntersTrigger::EntersFrom(
                    Zone::Graveyard | Zone::Library | Zone::Hand
                ))
            ) && !trigger.delayed
                && reads(players) =>
        {
            Ok(())
        }
        // "If that creature entered from a graveyard or you cast it from a graveyard": the player
        // who cast the permanent's spell.
        Players::You | Players::EachOpponent
            if matches!(
                classified,
                ClassifiedTrigger::Enters(EntersTrigger::EntersFromOrCastFrom(_))
            ) && !trigger.delayed
                && !trigger.batched =>
        {
            Ok(())
        }
        Players::Who(
            inner,
            vellum_card::Condition::Compare(
                vellum_card::Amount::PlayerCounters(vellum_card::Players::You, _),
                _,
                vellum_card::Amount::Fixed(_),
            ),
        ) if has_player && reads(inner) => Ok(()),
        ref players if has_player && reads(players) => Ok(()),
        Players::You
        | Players::EachOpponent
        | Players::Target(_)
        | Players::YouAndTarget(_)
        | Players::ControllerOf(_)
        | Players::OpponentsOfController(_)
        | Players::OwnerOf(_)
        | Players::Enchanted
        | Players::ThatPlayer
        | Players::DefendingPlayer
        | Players::ModeChooser
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::NotedInDraft(_)
        | Players::LeastLife
        | Players::Who(..)
        | Players::SubgameNonwinners
        | Players::ClashOpponent
        | Players::RightOfController
        | Players::NextSeated(..)
        | Players::OneOfChosen
        | Players::OtherChosen
        | Players::WhoChose(_)
        | Players::ChosenForCost
        | Players::YouAndChosen
        | Players::YouAndThatPlayer
        | Players::YouAndDefendingPlayer
        | Players::YouAndAttacked
        | Players::Unable
        | Players::OpponentsUnable
        | Players::SacrificedThisWay
        | Players::AttackedThisTurn
        | Players::ControllerWhenBlockedBy { .. }
        | Players::LostLifeThisTurn
        | Players::TargetOrController(_)
        | Players::DamagedOpponents
        | Players::VotingWithYou(_)
        | Players::YouAnd(_)
        | Players::DamagedThisWay
        | Players::Unpaid
        | Players::HighestRollers
        | Players::WithNumber(_)
        | Players::DidntDiscard(_)
        | Players::DidntDiscardCount { .. }
        | Players::DealtCombatDamageByThisThisTurn
        | Players::AttackedByThisTurn(_)
        | Players::OpponentsWhoAttackedYou
        | Players::OpponentsWho(_)
        | Players::OpponentsControllingMore(_)
        | Players::ControllingMostPermanents
        | Players::EachOther(_)
        | Players::EachTeammate => Err(Unmatched::Whose),
    };
    subject.and(whose)?;
    if let TriggerEvent::ControlChanges { ref from } | TriggerEvent::DamagePreventedTo(ref from) =
        trigger.event
        && !reads(from)
    {
        return Err(Unmatched::Whose);
    }
    // The matcher of an attachment compares the host with the ability's own permanent, "becomes
    // attached to this creature", and with no other object that a filter may name.
    if let TriggerEvent::BecomesAttached { to, .. } | TriggerEvent::EntersAttached(to) =
        trigger.event
        && *to != Filter::OneOf(&vellum_card::Objects::This)
        && to.compares_names()
    {
        return Err(Unmatched::Subject);
    }
    // Only the matcher of a cast reads the amount a spell's mana value is compared with
    // (`vellum_rules`' trigger matcher, [`vellum_card::StatValue::Amount`]) and passes the
    // source a spell's targets are compared with ([`vellum_card::Filter::Targets`]), which the
    // matcher of an activated ability passes too. It alone finds the cards
    // a spell is compared with ([`vellum_card::Filter::compares_with_cards`]), but for those exiled
    // with the source, which two more matchers find ([`namesakes`]).
    if let Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) = trigger.subject
        && kind != EventKind::Cast
        && (filter.reads_amount().is_some()
            // It compares a spell with the name its source chose too.
            || filter == Filter::Chosen(ChosenKind::CardName) && !trigger.is_of_a_named_source()
            || filter.compares_with_cards() && !namesakes::finds_exiled(trigger, kind, &filter)
            // Only the matcher of declared attackers finds what the source is attached to.
            || trigger.subject.is_this_or_host()
                && !matches!(classified, ClassifiedTrigger::Attack(AttackTrigger::Attacks))
            // The matcher of a permanent dealt damage asks which creature the source is paired with
            // while both are on the battlefield, which an event of one leaving could not.
            || trigger.subject.is_this_or_partner()
                && !matches!(
                    trigger.event,
                    TriggerEvent::IsDealtDamage { to: vellum_card::DamageTaker::Permanent, .. }
                )
            || filter.reads_spell_targets() && kind != EventKind::Acted)
    {
        return Err(Unmatched::Subject);
    }
    if trigger.delayed {
        delayed(trigger, kind)
    } else {
        Ok(Some(kind))
    }
}

/// Whether `trigger` is on damage dealt to a permanent the trigger's filter accepts, or on the
/// damage a spell deals to its only target.
const fn to_a_permanent_from_any_source(trigger: &Trigger) -> bool {
    matches!(
        trigger.event,
        TriggerEvent::DealsDamage {
            to: vellum_card::DealtTo::Permanent(_) | vellum_card::DealtTo::SoleTarget(_),
            ..
        }
    )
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
                } else if let Some(kind) = raised::for_a_listener(trigger) {
                    delayed_events |= Listens::event(kind);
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
    if ability.limit() == Limit::FirstTimeEachTurn && !ability.records_first_time_of(trigger) {
        Err(Unmatched::FirstTime)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests;
