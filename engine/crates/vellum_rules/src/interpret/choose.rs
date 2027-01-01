//! Object selection by [`vellum_card::Effect::Choose`], [`vellum_card::Effect::ChooseAtRandom`]
//! and [`vellum_card::Effect::ChooseRandomUpTo`].
//! These instructions find the candidates and pass the selected object to the next instruction
//! in an [`Outcome`], and [`vellum_card::Effect::ChooseFor`] has the source remember it. Player choices are asked through [`super::choices`].
//!
//! Implements: none. The resolution choice rule belongs to the choices module.

use vellum_card::{Amount, Objects, Players, Prompt, Purpose, PutOnto, Subtype};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::{Decision, DecisionKind};
use crate::filter::Filter;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::choices::{
    choose_a_player, hidden_pick, may_pick, pick, pick_options, pick_or_end_about, pick_prepared,
};
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::profile::Stops;
use crate::replacement::event::{Entry, Event};
use crate::replacement::has_nothing_to_enchant;
use crate::state::Zone;

/// [`vellum_card::Effect::Choose`] asks the player to pick an object while applying the effect
/// (see [CR 608.2d]): "the player announces these while applying the effect." An ordinary
/// pick uses [`pick`], or [`may_pick`] when the player may decline. With no candidates only a
/// [`hidden_pick`] is asked. A hidden pick is asked again, among the cards not yet chosen, until
/// the prompt's `most` are chosen or the player chooses none. The outcome is the objects chosen.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    among: Objects,
    prompt: Prompt,
    how: (bool, bool),
) -> Result<Outcome<L>, Stop> {
    // "Attach {name} to a Samurai." is about the Equipment the loop is on, or outside a loop about
    // the Aura that granted the ability.
    let about = if prompt.purpose == Purpose::AttachTo {
        let scene = run.scene();
        let mut about = scene.objects(Objects::Each);
        if about.is_empty() {
            about = scene.objects(Objects::Granter);
        }
        // One that has left has nothing to be attached to, so nobody is asked.
        if about.is_empty() {
            return Ok(Outcome::NOTHING);
        }
        about
    } else {
        Bitboard::EMPTY
    };
    about_instruction(run, player, among, prompt, how, about)
}

/// Those of `hosts` that the Aura or Equipment in `attachment` can be attached to, for a player to
/// choose from (see CR 608.2d): "The player can't choose an option that's illegal or impossible".
/// A creature with shroud is one of them, since no target is chosen, and one with protection from
/// the attachment is not.
#[cold]
#[inline(never)]
fn possible_hosts<L: Layout>(
    run: &mut Run<'_, '_, L>,
    attachment: L::Slot,
    hosts: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Stop> {
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    let (s, t) = (&*game.state, game.table);
    Ok(hosts.filter(|host| crate::actions::attach::may_attach(s, t, attachment, host)))
}

/// Those of `cards` that `onto`, the instruction after the choice, could put onto the
/// battlefield (see CR 608.2d): "The player can't choose an option that's illegal or impossible".
/// An Aura with nothing it could enchant is not one of them (see CR 303.4g): "the Aura remains in
/// its current zone, unless that zone is the stack".
#[cold]
#[inline(never)]
fn able_to_enter<L: Layout>(
    run: &mut Run<'_, '_, L>,
    onto: &PutOnto,
    cards: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Stop> {
    if !run.game().table.subtypes().has(Subtype::Aura).possible() {
        return Ok(cards);
    }
    // Under its owner's control where no player is named. An opponent is not chosen until the
    // card moves, so nothing is ruled out before then.
    let controller = match onto.under {
        None => None,
        Some(Players::EachOpponent) => return Ok(cards),
        Some(player) => run.scene().players(player).sole(),
    };
    let entry = Entry {
        controller,
        changed: crate::zones::entry_change(run, onto.changed),
        ..Entry::default()
    };
    let game = run.game();
    let mut able = cards;
    for slot in cards.one_per_stack().sorted(|slot| slot) {
        if !matches!(
            game.state.object(slot).zone(),
            Zone::Battlefield | Zone::Stack
        ) && has_nothing_to_enchant(game.state, game.table, game.sink, slot, entry)?
        {
            able.remove(slot);
        }
    }
    Ok(able)
}

/// [`instruction`], whose prompt is about `about`, if it is about anything.
pub(super) fn about_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    among: Objects,
    prompt: Prompt,
    (optional, hidden): (bool, bool),
    about: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    let mut candidates = run.scene().objects(among);
    if let Some(onto) = run.registers.entering.take() {
        candidates = able_to_enter(run, onto, candidates)?;
    }
    if prompt.purpose == Purpose::AttachTo
        && let Some(attachment) = about.one_per_stack().sole()
    {
        candidates = possible_hosts(run, attachment, candidates)?;
        // A player who may decline isn't offered the host it already has: attaching it there does
        // nothing (see CR 701.3b), as declining does.
        if optional && let Some(host) = run.state().object(attachment).attached_to() {
            candidates.remove(host);
        }
    }
    // With nothing to choose, no one is asked who chooses, except for an optional hidden pick
    // whose candidates are filtered in a hidden zone (other players do not know whether any card
    // passes). A mandatory unfiltered hand pick has public hand size, so an empty hand does
    // nothing (see CR 609.3).
    if candidates.is_empty() && (!hidden || !optional) {
        return Ok(Outcome::NOTHING);
    }
    let Some(player) = chooser(run, player)? else {
        return Ok(Outcome::NOTHING);
    };
    // Cards a filter chooses in a zone are named by it ("Put an artifact, creature,
    // enchantment, or land card onto the battlefield?").
    let described = described_filter(among, prompt.purpose);
    if hidden {
        let (game, resolution) = run.resolving();
        let most = u32::from(prompt.most.max(1));
        let mut chosen = Bitboard::EMPTY;
        loop {
            let taken = game.state.each_token(chosen).count();
            if taken >= u64::from(most) {
                break;
            }
            // The prompt says how many the run still takes.
            let left = u16::try_from(u64::from(most) - taken).unwrap_or(u16::MAX);
            let remaining = candidates & !chosen;
            if !optional && remaining.is_empty() {
                break;
            }
            let picked = resolution.described_by(described, |resolution| {
                if optional {
                    hidden_pick(game, resolution, player, remaining, prompt.most(left))
                } else if let Some(only) = game.state.each_token(remaining).sole()
                    && game.state.profile().stops != Stops::Forced
                {
                    Ok(Some(only))
                } else {
                    let list = pick_options(game, remaining)?;
                    let d = Decision::options(
                        player,
                        DecisionKind::ChooseObject,
                        list,
                        prompt.most(left),
                    );
                    resolution.answer_hidden(game, &d)
                }
            })?;
            let Some(slot) = picked else { break };
            chosen.insert(slot);
        }
        if chosen.is_empty() {
            return Ok(Outcome::NOTHING);
        }
        return Ok(Outcome {
            hidden: true,
            ..Outcome::acted_on(run.state(), chosen)
        });
    }
    let before = candidates & run.registers.chosen_for_votes;
    let (game, resolution) = run.resolving();
    let chosen = resolution.described_by(described, |resolution| {
        if optional && !about.is_empty() {
            pick_or_end_about(game, resolution, player, candidates, prompt, about)
        } else if !about.is_empty() {
            let candidates = crate::engine::collapse(game.state, candidates);
            pick_prepared(game, resolution, player, candidates, prompt, about).map(Some)
        } else if optional {
            may_pick(game, resolution, player, candidates, prompt)
        } else if !before.is_empty() {
            let collapsed = crate::engine::collapse(game.state, before)
                | crate::engine::collapse(game.state, candidates & !before);
            pick_prepared(game, resolution, player, collapsed, prompt, about).map(Some)
        } else {
            pick(game, resolution, player, candidates, prompt).map(Some)
        }
    })?;
    Ok(chosen.map_or(Outcome::NOTHING, |slot| {
        if game.sink.records_resolution()
            && prompt.purpose == Purpose::Choose
            && (candidates & !game.state.permanents().slots()).is_empty()
        {
            game.sink.note(Event::PermanentAffected {
                object: game.state.object_ref(slot),
                controller: game.state.controller(slot),
                source_controller: resolution.entry.controller(),
                impact: None,
            });
        }
        Outcome::acted_on(game.state, Bitboard::single(slot))
    }))
}

/// Who picks. "An opponent chooses": the controller says which one (see CR 608.2d).
fn chooser<L: Layout>(run: &mut Run<'_, '_, L>, player: Players) -> Result<Option<Seat>, Stop> {
    if player == Players::EachOpponent {
        let you = run.you();
        return choose_a_player(run, you, player);
    }
    Ok(run.chooser(player))
}

fn described_filter(among: Objects, purpose: Purpose) -> Filter {
    match among {
        Objects::InZoneOf { filter, .. }
        | Objects::Matching(_, filter)
        | Objects::WasAttachedToThis(&filter)
        | Objects::WasAttachedToTarget(_, &filter) => filter,
        Objects::And(Objects::InZoneOf { filter, .. }, Objects::InZoneOf { filter: other, .. })
            if filter == other =>
        {
            *filter
        }
        // "Choose a white Dragon." and "Attach Leonin Scimitar to a creature you control."
        Objects::All { filter, .. }
            if matches!(purpose, Purpose::ChooseOfColor | Purpose::AttachTo) =>
        {
            filter
        }
        Objects::This
        | Objects::HostOfTarget(_)
        | Objects::OtherExiledWithThis
        | Objects::Target(_)
        | Objects::AttachedTo
        | Objects::Those
        | Objects::VoteLeaders
        | Objects::Each
        | Objects::LastOfThose
        | Objects::GotCounters
        | Objects::LookedAt
        | Objects::Sacrificed
        | Objects::DestroyedBySpell
        | Objects::CounteredSources
        | Objects::SourcesToCounter
        | Objects::Tapped
        | Objects::Milled
        | Objects::Discarded
        | Objects::DiscardedBy(_)
        | Objects::MovedForPlayer(_)
        | Objects::ExiledThisWay
        | Objects::ExiledForThisCost
        | Objects::CreatedThisWay
        | Objects::PutIntoGraveyardThisWay
        | Objects::TriggeredOn
        | Objects::TriggeredOnIn(_)
        | Objects::TriggeringSpellTarget
        | Objects::TriggeredDealer
        | Objects::ThisIn(_)
        | Objects::Granter
        | Objects::Creator
        | Objects::AttachedToOf(_)
        | Objects::ExiledWithThis
        | Objects::LastExiledCreatureWithThis
        | Objects::ChosenPermanent
        | Objects::Pair
        | Objects::And(..)
        | Objects::LibraryTop { .. }
        | Objects::LibraryBottom { .. }
        | Objects::AllButLibraryBottom { .. }
        | Objects::TopOfYourGraveyard(_)
        | Objects::GraveyardTop { .. }
        | Objects::GraveyardBottom(_)
        | Objects::ExceptThose(_)
        | Objects::BandedWith(_)
        | Objects::BlockedEarlierBy(_)
        | Objects::BlockedThisTurnBy(_)
        | Objects::BlockedOrWasBlockedByThisTurn(_)
        | Objects::ExceptThoseOf(..)
        | Objects::PutOntoBattlefieldWithThis
        | Objects::AssimilatedWithThis
        | Objects::DiedThisTurnDamagedByThis
        | Objects::NotedByThisStill(_)
        | Objects::Convoked
        | Objects::RevealedBy(_)
        | Objects::RevealedAsNamed
        | Objects::DrawnThisTurn(_)
        | Objects::Carried
        | Objects::CarriedPart(_)
        | Objects::CarriedYouControl
        | Objects::All { .. }
        | Objects::CardsIn { .. }
        | Objects::Everywhere(_)
        | Objects::Paid(_)
        | Objects::Other(_) => Filter::Any,
    }
}

/// [`vellum_card::Effect::ChooseAtRandom`] picks one object uniformly at random from `among`,
/// or nothing if `among` is empty (see [CR 609.3]): "it does only as much as possible."
/// The outcome is the chosen object.
///
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
pub(super) fn at_random_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
) -> Result<Outcome<L>, Full> {
    let candidates = run.scene().objects(among);
    if candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let game = run.game();
    let chosen = crate::chance::pick_at_random(game.state, game.table, game.sink, candidates)?;
    let chosen = crate::zones::tokens::stack::split_one(game.state, game.sink, chosen)?;
    run.registers.at_random = Bitboard::single(chosen);
    Ok(Outcome::acted_on(run.state(), Bitboard::single(chosen)))
}

/// [`vellum_card::Effect::ChooseRandomUpTo`] picks `count` different objects of `among`
/// uniformly at random, one after another without replacement, or all of them if there are
/// fewer (see [CR 609.3]): "it does only as much as possible." The count is found once (see
/// [CR 608.2h]). Each token of a stack is an object of its own, so the stack stays a candidate,
/// for the tokens left in it, until its last token is chosen.
/// The outcome is the objects chosen, for the next instruction to act on together.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
#[cold]
#[inline(never)]
pub(super) fn randoms<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
    count: Amount,
) -> Result<Outcome<L>, Full> {
    let count = run.scene().count_amount(count)?;
    let mut candidates = run.scene().objects(among);
    let mut chosen = Bitboard::EMPTY;
    while run.state().each_token(chosen).count() < u64::from(count) && !candidates.is_empty() {
        let game = run.game();
        let picked = crate::chance::pick_at_random(game.state, game.table, game.sink, candidates)?;
        let one = crate::zones::tokens::stack::split_one(game.state, game.sink, picked)?;
        chosen.insert(one);
        // A stack keeps its other members, which are still to be chosen from.
        if one == picked {
            candidates.remove(picked);
        }
    }
    run.registers.at_random = chosen;
    if chosen.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// [`vellum_card::Effect::ChooseFor`] makes the card `card` names the last one chosen for the
/// object the ability is on ([`vellum_kernel::State::choose_last`]), which another ability of
/// that object reads (see [CR 607.2d]): "The second ability refers only to a choice made as a
/// result of the first ability." A source that has left its zone since is gone, so nothing can
/// refer to the choice, and a card that is no longer in exile is no longer a card exiled with
/// it. The outcome is the card.
///
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
#[cold]
#[inline(never)]
pub(super) fn remember_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    card: Objects,
) -> Result<Outcome<L>, Full> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(card) = run.scene().sole(card) else {
        return Ok(Outcome::NOTHING);
    };
    let state = &mut *run.game().state;
    if state.current(source).is_none() || state.object(card).zone() != Zone::Exile {
        return Ok(Outcome::NOTHING);
    }
    state.choose_last(card, source)?;
    Ok(Outcome::acted_on(run.state(), Bitboard::single(card)))
}
