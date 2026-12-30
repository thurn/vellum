//! The instructions that keyword actions and keyword abilities define
//! ([`KeywordEffect`]), reached from the interpreter's one arm for
//! [`vellum_card::Effect::Keyword`]. Each has its own module here.
//!
//! Implements: CR 407.4, CR 701.16, CR 701.30, CR 701.35, CR 701.36, CR 701.39, CR 701.48, CR 701.50, CR 701.53, CR 701.60, CR 701.63, CR 701.64, CR 701.68a, CR 701.68c, CR 701.70, CR 701.71, CR 702.55, CR 702.65, CR 702.72, CR 702.95, CR 702.99, CR 702.110, CR 702.112, CR 702.116, CR 702.123, CR 702.171

mod activate_each;
mod ante;
mod attached;
mod attack_after_control;
mod aura_swap;
mod become_attacking;
mod behold;
mod blight;
mod bolster;
mod champion;
mod change_loyalty;
mod choose_sector;
mod cipher;
mod clash;
mod combat_only;
mod connive;
mod destroy_then_damage;
mod detain;
mod dig_and_fight;
mod empower_jace;
mod endure;
mod exchange_blockers;
mod exploit;
mod fabricate;
mod fight_paired;
mod gain_in_exile;
mod gain_suspend;
mod harness;
mod haunt;
mod ignore;
mod incubate;
mod investigate;
mod keep_in_hand;
mod learn;
mod link_exiled;
mod lose_mana;
mod mobilize;
mod move_blocker;
mod myriad;
pub(crate) mod next_spell;
mod next_time;
mod note_mana;
mod noted_card;
mod opponent_top;
mod pair;
pub(crate) mod paradigm;
mod pay_life_in_turns;
mod planechase;
mod populate;
mod random_number;
mod recruit;
mod reflect_prevented;
mod remember_sacrificed;
mod remove_all_but;
mod renown;
mod reorder_graveyard;
mod reselect_attack;
mod saddle;
mod shuffle_into_top;
mod suspect;
mod swap_blocks;

pub(super) use ante::antable;
pub(super) use behold::candidates as beholdable;
pub(crate) use gain_suspend::gain as gain_suspend;
pub(crate) use next_spell::{
    end_payment_grants as end_next_spell_payment_grants, protect as protect_next_spell,
};
pub(super) use pair::with_soulbond;
pub(super) use suspect::changing as changing_suspicion;
use vellum_card::{FaceDownWay, KeywordEffect, Objects, Players, PlayersEffect};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::objects::linked;
use crate::replacement::event::{Event, Impact, Reason};
use crate::zones;

/// Carries out one keyword-defined instruction. Out of line, so that a game whose cards use
/// none of them compiles no more into the interpreter's hot match than one call.
#[cold]
#[inline(never)]
#[allow(
    clippy::too_many_lines,
    reason = "one arm for each keyword instruction"
)]
pub(crate) fn keyword<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &KeywordEffect,
) -> Result<Outcome<L>, Stop> {
    match *effect {
        KeywordEffect::Bolster { player, count } => bolster::instruction(run, player, count),
        KeywordEffect::Blight { player, count } => blight::instruction(run, player, count),
        KeywordEffect::ChooseSector => choose_sector::instruction(run),
        KeywordEffect::RememberSacrificedOnSpell => Ok(remember_sacrificed::instruction(run)?),
        KeywordEffect::NoteNumberOnSpell(amount) => Ok(remember_sacrificed::note(run, *amount)?),
        KeywordEffect::EmpowerJace(count) => empower_jace::instruction(run, count),
        KeywordEffect::Populate { player } => {
            populate::instruction(run, player, vellum_card::Arrival::NONE)
        }
        KeywordEffect::PopulateArriving { player, arrival } => {
            populate::instruction(run, player, *arrival)
        }
        KeywordEffect::Incubate {
            player,
            count,
            token,
        } => incubate::instruction(run, player, count, token),
        KeywordEffect::Investigate {
            player,
            count,
            token,
        } => investigate::instruction(run, player, count, token),
        KeywordEffect::InvestigateTimes {
            player,
            times,
            token,
        } => investigate::times(run, player, *times, token),
        KeywordEffect::CreateAttached { player, token, to } => {
            attached::instruction(run, player, token, to)
        }
        KeywordEffect::ExileFaceDown(objects) => Ok(exile_face_down(run, objects)?),
        KeywordEffect::ShuffleIntoTop { card, count } => {
            shuffle_into_top::instruction(run, card, count)
        }
        KeywordEffect::ExileFaceDownLinked(objects) => Ok(exile_face_down_linked(run, objects)?),
        KeywordEffect::ExileFaceDownSeenBy { cards, viewer } => {
            Ok(exile_face_down_seen_by(run, cards, viewer, false)?)
        }
        KeywordEffect::ExileFaceDownLinkedSeenBy { cards, viewer } => {
            Ok(exile_face_down_seen_by(run, cards, viewer, true)?)
        }
        KeywordEffect::CloakShuffled(objects) => {
            crate::actions::cloak_pile::instruction(run, objects, FaceDownWay::Cloak, false)
        }
        KeywordEffect::CloakShuffledTapped(objects) => {
            crate::actions::cloak_pile::instruction(run, objects, FaceDownWay::Cloak, true)
        }
        KeywordEffect::ManifestShuffled(objects) => {
            crate::actions::cloak_pile::instruction(run, objects, FaceDownWay::Manifest, false)
        }
        KeywordEffect::DestroyThenDamageByPower { objects, player } => {
            Ok(destroy_then_damage::instruction(run, objects, player)?)
        }
        KeywordEffect::TurnFaceDownAs(objects, way) => Ok(crate::objects::turn_down::instruction(
            run,
            objects,
            way.face(),
        )?),
        KeywordEffect::CombatOnly(objects) => Ok(combat_only::instruction(run, objects)?),
        KeywordEffect::Detain(objects) => Ok(detain::instruction(run, objects)?),
        KeywordEffect::CopyKeywordCounters { from, to, keywords } => Ok(
            crate::zones::counters::copied_keywords::instruction(run, from, to, keywords)?,
        ),
        KeywordEffect::IgnoreThis => Ok(ignore::instruction(run)?),
        KeywordEffect::MayPayToEnd(rule) => Ok(ignore::may_pay_to_end(run, rule)?),
        KeywordEffect::ReturnFaceDown(objects) => {
            crate::actions::return_face_down::instruction(run, objects)
        }
        KeywordEffect::ReturnFaceDownUnder(objects, under) => {
            crate::actions::return_face_down::under(run, objects, under)
        }
        KeywordEffect::ReturnFaceDownTappedAs(objects, under, way) => {
            crate::actions::return_face_down::under_tapped(run, objects, under, way)
        }
        KeywordEffect::PutFaceDownWithNotedName { objects, way } => {
            noted_card::put_face_down(run, objects, way)
        }
        KeywordEffect::MayCastCopyWithNotedName => noted_card::may_cast_copy(run),
        KeywordEffect::ReturnFaceDownLand { cards, subtype } => {
            crate::actions::return_face_down::as_land(run, cards, subtype)
        }
        KeywordEffect::Connive { objects, count } => connive::instruction(run, objects, count),
        KeywordEffect::Endure {
            objects,
            count,
            token,
        } => endure::instruction(run, objects, count, token),
        KeywordEffect::Recruit { player, token } => recruit::instruction(run, player, token),
        KeywordEffect::RemoveAllBut { kind, keep } => remove_all_but::instruction(run, kind, keep),
        KeywordEffect::Learn(players) => learn::instruction(run, players),
        KeywordEffect::Clash { opponent } => clash::instruction(run, opponent),
        KeywordEffect::Exploit => exploit::instruction(run),
        KeywordEffect::LookAgainForLife { n, life } => {
            crate::zones::library::look_again::instruction(run, n, life)
        }
        KeywordEffect::Fabricate { count, token } => fabricate::instruction(run, count, token),
        KeywordEffect::BecomeRenowned(objects) => Ok(renown::instruction(run, objects)?),
        KeywordEffect::Pair { with } => pair::instruction(run, with),
        KeywordEffect::Champion { filter } => champion::instruction(run, *filter),
        KeywordEffect::PairedWith(objects) => Ok(pair::partners(run, objects)),
        KeywordEffect::BecomeSaddled(objects) => Ok(saddle::instruction(run, objects)?),
        KeywordEffect::Suspect(objects) => suspect::instruction(run, objects),
        KeywordEffect::Unsuspect(objects) => Ok(suspect::end(run, objects)?),
        // Converting follows the rules of transforming (see CR 701.28a).
        KeywordEffect::Convert(objects) => crate::actions::transform::instruction(run, objects),
        // The definition check takes only the permanents the ability carries.
        KeywordEffect::PhaseIn(_) => Ok(crate::objects::phasing::phase_in_instruction(run)?),
        // No supported format has a planar die (see CR 901.3), and an effect does only as much
        // as it can (see CR 609.3).
        KeywordEffect::RollPlanarDie => Ok(Outcome::NOTHING),
        // "If a spell or ability puts a double-faced card onto the battlefield 'transformed' or
        // 'converted,' it enters the battlefield with its back face up." (see CR 712.11a)
        KeywordEffect::ReturnConverted(cards) => Ok(crate::actions::transform::return_instruction(
            run, cards, false, None, None,
        )?),
        KeywordEffect::Ungoad(objects) => Ok(crate::actions::goad::end(run, objects)),
        KeywordEffect::GoadNamedHere => Ok(crate::actions::goad::named_here(run)?),
        KeywordEffect::GainSuspend(objects) => gain_suspend::instruction(run, objects),
        KeywordEffect::GainInExile(given) => Ok(gain_in_exile::instruction(run, given)?),
        KeywordEffect::GrantSpellAbility(given) => Ok(gain_in_exile::grant_spell(run, given)?),
        KeywordEffect::LinkExiled { cards, to } => Ok(link_exiled::instruction(run, cards, to)?),
        KeywordEffect::DigBothAndFight {
            opponent,
            look,
            filter,
        } => dig_and_fight::instruction(run, opponent, look, &filter),
        KeywordEffect::RepeatDamageWatch(objects, index) => {
            // See CR 603.7b: "unless it has a stated duration, such as “this turn.”"
            // The indexed trigger carries the duration. Register it just once, as for Delay.
            Ok(crate::stack::delayed_triggers::instruction(
                run,
                vellum_card::AbilityIx::new(index),
                None,
                Some(objects),
            )?)
        }
        KeywordEffect::DelayForCountersPut(index) => {
            Ok(crate::stack::delayed_triggers::per_counter::instruction(
                run,
                vellum_card::AbilityIx::new(index),
            )?)
        }
        KeywordEffect::RemoveFromCombat(objects) => Ok(remove_from_combat(run, objects)?),
        KeywordEffect::MoveBlocker { blocker } => move_blocker::instruction(run, blocker, false),
        KeywordEffect::MayMoveBlocker { blocker } => move_blocker::instruction(run, blocker, true),
        KeywordEffect::BecomeAttacking { objects, with } => {
            become_attacking::instruction(run, objects, with)
        }
        KeywordEffect::ExchangeBlockers(attackers) => {
            Ok(exchange_blockers::instruction(run, attackers)?)
        }
        KeywordEffect::RemoveFromCombatUnblocking(objects) => {
            Ok(move_blocker::remove_unblocking(run, objects)?)
        }
        KeywordEffect::SwapWhatTheyBlock(objects) => Ok(swap_blocks::instruction(run, objects)?),
        KeywordEffect::EndCombatPhase => {
            let (game, resolving) = run.resolving();
            if crate::turn::end_the_combat_phase(game, resolving)? {
                return Err(Stop::EndCombatPhase);
            }
            Ok(Outcome::NOTHING)
        }
        KeywordEffect::ReselectAttackTarget {
            attackers,
            optional,
        } => reselect_attack::instruction(run, attackers, optional, false),
        KeywordEffect::ReselectAttackedPlayer(attackers) => {
            reselect_attack::instruction(run, attackers, true, true)
        }
        KeywordEffect::MoveAttackers { attackers, player } => {
            reselect_attack::move_to(run, attackers, player)
        }
        KeywordEffect::AttackAfterControl { creatures, player } => {
            Ok(attack_after_control::instruction(run, creatures, player)?)
        }
        KeywordEffect::MoveAllCounters { from, to } => {
            Ok(crate::zones::counters::moved::all(run, from, to)?)
        }
        KeywordEffect::MoveAllCountersOfKind { from, to, kind } => Ok(
            crate::zones::counters::moved::all_of_kind(run, from, to, kind)?,
        ),
        KeywordEffect::MoveCounters {
            from,
            to,
            kind,
            count,
        } => Ok(crate::zones::counters::moved::up_to(
            run, from, to, kind, count,
        )?),
        KeywordEffect::NextSpellCantBeCountered(players) => next_spell::instruction(run, players),
        KeywordEffect::CantBeCountered(spells) => next_spell::protect_now(run, spells),
        KeywordEffect::NextSpellHas(players, keyword) => next_spell::give(run, players, keyword),
        KeywordEffect::NextSpellCostsLess(players, less) => {
            next_spell::costs_less(run, players, less)
        }
        KeywordEffect::NextSpellFree(players, free) => next_spell::free(run, players, free),
        KeywordEffect::NextSpellMayFlash(next) => next_spell::may_flash(run, next),
        KeywordEffect::NextSpellHasStorm(players, mark) => next_spell::storm(run, players, mark),
        KeywordEffect::NextSpellReduction(amount) => next_spell::reduction(run, amount),
        KeywordEffect::NextSpellLifeCost => next_spell::life_cost(run),
        KeywordEffect::NextSpellCascade(_) => Ok(next_spell::cascade(run, effect, Players::You)?),
        KeywordEffect::NextCascadeFor(players) => Ok(next_spell::cascade(run, effect, players)?),
        // No format supplies a planar deck or an active plane.
        KeywordEffect::MayPlaneswalk(_) | KeywordEffect::ChaosEnsues => {
            Ok(planechase::nothing_happens(run))
        }
        KeywordEffect::ExileOnResolve(spells) => {
            crate::casting::exile_linked_as_resolves(run, spells)?;
            Ok(Outcome::NOTHING)
        }
        KeywordEffect::NextResolveToHand { player, .. } => Ok(
            crate::replacement::lasting::next_resolve::instruction(run, effect, player)?,
        ),
        KeywordEffect::Behold { filter } => behold::instruction(run, *filter),
        KeywordEffect::WishUnrevealed { filter, to } => {
            crate::zones::outside::wish_unrevealed(run, filter, to)
        }
        KeywordEffect::ChooseRandomNumber { min, max } => {
            Ok(random_number::instruction(run, min, max)?)
        }
        KeywordEffect::ExcessToController { to, amount } => Ok(
            crate::combat::damage::split::excess_reported(run, to, amount)?,
        ),
        KeywordEffect::ModifyAtRandom(by) => crate::continuous::modify_at_random(run, by),
        KeywordEffect::ChangeLoyalty(delta) => Ok(change_loyalty::instruction(run, delta)?),
        KeywordEffect::ExtraTurn(extra) => {
            Ok(crate::continuous::turns::extra_turn_with_rule(run, extra)?)
        }
        KeywordEffect::NextTime(next) => Ok(next_time::instruction(run, next)?),
        KeywordEffect::Ante(ante) => Ok(ante::instruction(run, ante)?),
        KeywordEffect::Players(PlayersEffect::ReorderGraveyard(players)) => {
            reorder_graveyard::instruction(run, players)
        }
        KeywordEffect::Players(PlayersEffect::PayLifeInTurns(players)) => {
            pay_life_in_turns::instruction(run, players)
        }
        KeywordEffect::Players(PlayersEffect::KeepInHandShuffleRest { players, most }) => {
            keep_in_hand::instruction(run, players, most)
        }
        KeywordEffect::Players(PlayersEffect::LoseUnspentMana(players)) => {
            Ok(lose_mana::instruction(run, players)?)
        }
        KeywordEffect::Players(PlayersEffect::TakeUnspentMana(players)) => {
            Ok(lose_mana::take(run, players)?)
        }
        KeywordEffect::Players(PlayersEffect::ActivateManaAbilityOfEach { players, among }) => {
            activate_each::instruction(run, players, &among)
        }
        KeywordEffect::Players(PlayersEffect::ExileOpponentTopFaceDown(players)) => {
            opponent_top::instruction(run, players)
        }
        KeywordEffect::Harness => Ok(harness::instruction(run)?),
        KeywordEffect::NoteManaSpent => Ok(note_mana::instruction(run)?),
        KeywordEffect::NoteManaAmountSpent => Ok(note_mana::amounts(run)?),
        KeywordEffect::CopyEachAndOfferCast(cards) => {
            let cards = run.scene().objects(cards);
            let player = run.resolution().controller();
            let (game, resolution) = run.resolving();
            let cast = crate::casting::start::offer_any_number(
                game,
                resolution,
                cards,
                player,
                vellum_card::CastTerms::FREE,
                None,
                true,
                vellum_card::CastFace::Up,
                0,
                None,
            )?;
            let outcome = Outcome::acted_on(run.state(), cast);
            Ok(run.optional_taken(outcome)?)
        }
        KeywordEffect::ReflectPrevented => Ok(reflect_prevented::instruction(run)?),
        KeywordEffect::Cipher => cipher::instruction(run),
        KeywordEffect::ExileAndGrantCombatCast { cards, host } => {
            cipher::exile_and_grant_combat_cast(run, cards, host)
        }
        KeywordEffect::Paradigm => paradigm::instruction(run),
        KeywordEffect::Myriad => myriad::instruction(run),
        KeywordEffect::FightPairedTokens { token, against } => {
            fight_paired::instruction(run, token, against)
        }
        KeywordEffect::Mobilize { count, token } => mobilize::instruction(run, count, token),
        KeywordEffect::AuraSwap => aura_swap::instruction(run),
        KeywordEffect::Haunt => haunt::instruction(run),
        KeywordEffect::DiscardSharingNames { player, filter } => {
            crate::actions::discard::sharing_names_instruction(run, player, filter)
        }
        KeywordEffect::ManaOfMilledSymbols(player) => crate::mana::add_milled_symbols(run, player),
        KeywordEffect::CollectEvidenceX(player) => {
            crate::casting::payment::may_collect_evidence_x(run, player)
        }
        KeywordEffect::ExileAndCollectEvidence { card, n } => {
            crate::casting::payment::may_exile_and_collect_evidence(run, card, n)
        }
        KeywordEffect::Echo => {
            crate::keywords::echo::instruction(run)?;
            Ok(run.outcome())
        }
        KeywordEffect::CumulativeUpkeepAction(upkeep) => {
            crate::keywords::cumulative_upkeep::action(run, upkeep)?;
            Ok(run.outcome())
        }
        KeywordEffect::Recover => {
            crate::keywords::recover::instruction(run)?;
            Ok(run.outcome())
        }
    }
}

/// [`KeywordEffect::RemoveFromCombat`]: "Remove [objects] from combat" (see CR 506.4). One that
/// is neither attacking nor blocking is left as it is. The outcome is those removed.
fn remove_from_combat<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let mut left = run.permanents(objects);
    let mut removed = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        run.game().state.remove_from_combat(permanent);
        removed.insert(permanent.slot());
    }
    let game = run.game();
    // What a layer gives an attacking or blocking creature ends here.
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    Ok(Outcome::acted_on(run.state(), removed))
}

/// Tells a player who watches that the resolving instruction changed what the permanents in
/// `slots` are, for the cue on them. Nothing in the rules reads it, and a search records nothing.
fn note_affected<L: Layout>(
    run: &mut Run<'_, '_, L>,
    slots: Bitboard<L::Slot>,
    impact: Option<Impact>,
) {
    let (game, resolution) = run.resolving();
    if !game.sink.records_resolution() {
        return;
    }
    game.sink.together();
    let mut permanents = game.state.permanents_in(slots);
    while let Some(permanent) = game.state.next_permanent(&mut permanents) {
        let slot = permanent.slot();
        game.sink.note(Event::PermanentAffected {
            object: game.state.object_ref(slot),
            controller: game.state.controller(slot),
            source_controller: resolution.entry.controller(),
            impact,
        });
    }
    game.sink.apart();
}

/// [`KeywordEffect::ExileFaceDown`]: "Exile [objects] face down" (see CR 406.3). The outcome is
/// the cards that are in exile, as an exile's is.
fn exile_face_down<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let objects = run.to_exile(objects);
    if objects.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(objects)?;
    let found = run.with_piles(objects);
    let taker = run.taker();
    zones::exile_face_down_by(run.game(), taker, objects, Reason::Exile)?;
    let outcome = run.now_exiled(found)?;
    // "Cards exiled this way" includes a card exiled face down.
    run.keep_exiled(outcome.objects);
    Ok(outcome)
}

/// [`KeywordEffect::ExileFaceDownLinked`]: [`exile_face_down`], with the cards linked to the
/// object whose ability it is ([`linked::link`], see CR 607.2a). An ability with no source links
/// them to nothing.
fn exile_face_down_linked<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let source = run.resolution().source();
    let outcome = exile_face_down(run, objects)?;
    if let Some(source) = source {
        let by = run.resolution().text().0;
        linked::link_by(run.game(), outcome.objects, source, by)?;
    }
    Ok(outcome)
}

/// [`KeywordEffect::ExileFaceDownSeenBy`]: [`exile_face_down`], after which each of `viewer` may
/// look at the cards while they stay exiled (see CR 406.3). With `linked`, they are also linked as
/// [`exile_face_down_linked`] says ([`KeywordEffect::ExileFaceDownLinkedSeenBy`]).
fn exile_face_down_seen_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    viewer: Players,
    linked: bool,
) -> Result<Outcome<L>, Full> {
    let viewers = run.scene().players(viewer);
    let outcome = if linked {
        exile_face_down_linked(run, objects)?
    } else {
        exile_face_down(run, objects)?
    };
    let exiled = outcome.objects;
    run.game().state.allow_exile_look(exiled, viewers)?;
    for player in viewers.in_seat_order() {
        zones::look_at(run.game(), player, exiled);
    }
    Ok(outcome)
}
