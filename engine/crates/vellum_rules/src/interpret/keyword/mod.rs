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
mod combat;
mod combat_only;
mod connive;
mod designation;
mod destroy_then_damage;
mod detain;
mod dig_and_fight;
mod doubling_flips;
mod empower_jace;
mod endure;
mod exchange_blockers;
mod exploit;
mod fabricate;
mod face_down;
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
mod mill_until;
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
mod pay_mana_in_turns;
mod planechase;
mod populate;
mod random_number;
mod recruit;
mod reflect_prevented;
mod remember_player;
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
use vellum_card::{KeywordEffect, PlayersEffect, Types};

use crate::actions::discard;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::{Event, Impact};
use crate::resolution::Resolution;

/// `player` discards `n` cards, and how many of them were nonland cards, for connive and
/// recruit. A card that a replacement effect revealed and shuffled away is read as it was
/// shown, because another card may occupy its slot by now. One put into a library unrevealed has
/// no characteristics, so it counts as neither (see CR 701.9c).
#[cold]
#[inline(never)]
fn discard_nonlands<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    n: u32,
) -> Result<usize, Stop> {
    let outer = game.sink.revealed_discards.replace(Vec::new());
    let discarded = discard::discard_cards(game, resolution, player, n);
    let revealed = std::mem::replace(&mut game.sink.revealed_discards, outer);
    // A card in a graveyard has its front face's characteristics (see CR 712.6a).
    let found = discarded?.filter(|slot| {
        game.state.object(slot).zone().is_public()
            && !game
                .state
                .copiable(slot)
                .types(game.table)
                .contains(Types::LAND)
    });
    let shown = (revealed.iter().flatten())
        .filter(|(_, card)| !card.types(game.table).contains(Types::LAND))
        .count();
    let found = game.state().unstacked(found).count() as usize;
    Ok(found.saturating_add(shown))
}

/// Carries out one keyword-defined instruction. Out of line, so that a game whose cards use
/// none of them compiles no more into the interpreter's hot match than one call.
#[cold]
#[inline(never)]
pub(crate) fn keyword<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &KeywordEffect,
) -> Result<Outcome<L>, Stop> {
    match *effect {
        KeywordEffect::Bolster { player, count } => bolster::instruction(run, player, count),
        KeywordEffect::MillUntil {
            player,
            filter,
            most,
        } => Ok(mill_until::instruction(run, player, filter, most)?),
        KeywordEffect::RememberPlayer { objects, player } => {
            Ok(remember_player::instruction(run, objects, player)?)
        }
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
        KeywordEffect::BuryThoseRestOnTop { among } => {
            crate::zones::library::buried::instruction(run, among)
        }
        KeywordEffect::ShuffleIntoTop { card, count } => {
            shuffle_into_top::instruction(run, card, count)
        }
        KeywordEffect::DestroyThenDamageByPower { objects, player } => {
            Ok(destroy_then_damage::instruction(run, objects, player)?)
        }
        KeywordEffect::CombatOnly(objects) => Ok(combat_only::instruction(run, objects)?),
        KeywordEffect::CopyKeywordCounters { from, to, keywords } => Ok(
            crate::zones::counters::copied_keywords::instruction(run, from, to, keywords)?,
        ),
        KeywordEffect::IgnoreThis => Ok(ignore::instruction(run)?),
        KeywordEffect::MayPayToEnd(rule) => Ok(ignore::may_pay_to_end(run, rule)?),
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
        KeywordEffect::Pair { with } => pair::instruction(run, with),
        KeywordEffect::Champion { filter } => champion::instruction(run, *filter),
        KeywordEffect::PairedWith(objects) => Ok(pair::partners(run, objects)),
        // Converting follows the rules of transforming (see CR 701.28a).
        KeywordEffect::Convert(objects) => crate::actions::transform::instruction(run, objects),
        KeywordEffect::PhaseSwap { filter } => {
            Ok(crate::objects::phasing::swap_instruction(run, filter)?)
        }
        // The definition check takes only the permanents the ability carries.
        KeywordEffect::PhaseIn(_) => Ok(crate::objects::phasing::phase_in_instruction(run)?),
        KeywordEffect::PhaseOutUntilVisitRoll { objects, most } => Ok(
            crate::objects::phasing::until_visit_roll_instruction(run, objects, most)?,
        ),
        // No supported format has a planar die (see CR 901.3), and an effect does only as much
        // as it can (see CR 609.3).
        KeywordEffect::RollPlanarDie => Ok(Outcome::NOTHING),
        // "If a spell or ability puts a double-faced card onto the battlefield 'transformed' or
        // 'converted,' it enters the battlefield with its back face up." (see CR 712.11a)
        KeywordEffect::ReturnConverted(cards) => Ok(crate::actions::transform::return_instruction(
            run, cards, false, None, None,
        )?),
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
        KeywordEffect::CantBeCountered(spells) => next_spell::protect_now(run, spells),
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
        KeywordEffect::DoublingFlips { opponent, life } => {
            Ok(doubling_flips::instruction(run, opponent, life)?)
        }
        KeywordEffect::WishUnrevealed { filter, to } => {
            crate::zones::outside::wish_unrevealed(run, filter, to)
        }
        KeywordEffect::PutFromOutsideUnrevealed { filter } => {
            crate::zones::outside::put_from_outside_unrevealed(run, filter)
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
        KeywordEffect::Players(PlayersEffect::ReorderGraveyardAtRandom(players)) => {
            reorder_graveyard::at_random(run, players)
        }
        KeywordEffect::Players(PlayersEffect::ReorderGraveyard(players)) => {
            reorder_graveyard::instruction(run, players)
        }
        KeywordEffect::Players(PlayersEffect::PayLifeInTurns(players)) => {
            pay_life_in_turns::instruction(run, players)
        }
        KeywordEffect::Players(PlayersEffect::PayManaInTurns(players)) => {
            pay_mana_in_turns::instruction(run, players)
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
        KeywordEffect::FaceDown(effect) => face_down::face_down(run, effect),
        KeywordEffect::Combat(effect) => combat::combat(run, effect),
        KeywordEffect::NextSpell(next) => next_spell::next_spell(run, effect, next),
        KeywordEffect::Designation(effect) => designation::designation(run, effect),
    }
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
