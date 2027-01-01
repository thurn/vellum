//! What a plan leaves payable later: the costs a player may still face this turn.
//!
//! Implements: none. Estimates which costs a player may still face.

use crate::card::{Ability, AbilityKind, CostAction, Face, ManaCost, Rewrite, Timing, Types};
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Small, Table};
use crate::replacement::{controls_at_least, few_other_lands, holds_to_reveal};
use crate::state::{AbilityMask as _, State, TurnStep};
use crate::table::{Capability, GameTable, ManaFace};
use vellum_card::mana::SymbolCount;

mod outlook;

use outlook::{Memo, Outlook, outlook};

use super::Taps;
use super::rich::Sequence;
use super::solver::{Plan, PlanRef, Plans, each_plan};
use super::sources::{Sources, can_tap, controlled};
use crate::casting::instant_speed;

/// A cost the player might want to pay later: a card's mana cost, or an ability's
/// activation cost and the permanent it taps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct Later<L: Layout = Small> {
    pub(super) cost: ManaCost,
    /// The permanent whose {T} the cost includes, or none.
    taps: Option<L::Slot>,
}

/// The costs a payment should keep payable (§10): the mana costs of the player's cards in
/// hand and the activation costs of their permanents' abilities, each once.
pub(super) fn later_costs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> L::Queue<Later<L>, 32> {
    let mut later: L::Queue<Later<L>, 32> = Default::default();
    let mut add = |l: Later<L>| {
        if !later.iter().any(|&x| x == l) {
            later.push_if_room(l); // A heuristic: what a fixed layout has no room for is left.
        }
    };
    let spends = rule_change::spends_for_anything(s, t, player);
    let hand = s.hand_by_definition(player);
    for def in hand.iter().filter_map(|&slot| s.card_def(t, slot)) {
        for face in def.faces {
            if !face.types.intersects(Types::LAND) {
                add(Later {
                    cost: spends.matched(face.cost.with_x(0)),
                    taps: None,
                });
            }
            for a in face.abilities {
                if a.kind() == AbilityKind::Activated && a.cost().does(CostAction::Discard) {
                    add(Later {
                        cost: spends.matched(a.cost().mana.with_x(0)),
                        taps: None,
                    });
                }
            }
        }
    }
    for (slot, ability, a, taps) in activations(s, t, player) {
        // {0} may be paid instead.
        if rule_change::pays_nothing(s, t, player, slot, a) {
            continue;
        }
        let cost = crate::continuous::ability_cost::reduced_mana(s, t, player, slot, a).with_x(0);
        let spends = rule_change::spends_on_ability(s, t, player, slot, ability);
        // Each way to pay it counts as a cost to keep payable.
        for cost in spends.ways(spends.matched(cost)) {
            add(Later { cost, taps });
        }
    }
    later
}

/// The activated abilities other than loyalty abilities of the permanents `player`
/// controls, each with its permanent and the permanent its {T} cost taps, if it has one. An
/// ability with {T} in its cost is listed only where [`can_tap`] says the player may tap its
/// permanent now, and one without it is listed whether its permanent is tapped or not.
///
/// Most permanents, such as lands, have no activated ability. One whose face has none and
/// that was granted or lent none is skipped before its abilities are read, in a game with no
/// split card or card that merges, whose other faces' abilities the face's facts don't count.
fn activations<'s, L: Layout>(
    s: &'s State<L>,
    t: &'s GameTable,
    player: Seat,
) -> impl Iterator<
    Item = (
        L::Slot,
        crate::card::ObjectAbility,
        &'static Ability,
        Option<L::Slot>,
    ),
> + 's {
    let other_faces = t.can(Capability::OtherFaceAbilities);
    let grants = t.can(Capability::Grants);
    let may_activate = move |slot: L::Slot| {
        other_faces
            || s.definition(slot).facts(t).activates()
            || (grants && !s.granted_to(slot).is_empty())
    };
    controlled(s, player)
        .filter(move |&(slot, _)| may_activate(slot))
        .flat_map(move |(slot, d)| {
            let tappable = can_tap(s, t, player, slot, d);
            s.abilities(t, slot).filter_map(move |(ability, a)| {
                let taps = a.cost().does(CostAction::Tap);
                // An ability with {Q} only while its source is tapped (see CR 107.6).
                let untaps = a.cost().untaps() && !s.object(slot).is_tapped();
                (a.kind() == AbilityKind::Activated
                    && !a.is_for_opponents()
                    && !a.is_loyalty()
                    && (tappable || !taps)
                    && !untaps)
                    .then_some((slot, ability, a, taps.then_some(slot)))
            })
        })
}

/// How many activations of each `Sources::extras` class `plan` uses.
fn plan_extra_used<L: Layout>(sequence: Option<&Sequence<L::Mana>>) -> Taps<L> {
    let mut used: Taps<L> = Table::filled(0);
    if let Some(seq) = sequence {
        for step in &seq.steps {
            used[usize::from(step.extra)] += 1;
        }
    }
    used
}

/// Whether `plan` taps `slot` via an extra class (all members of that extra class are used).
fn extra_taps_slot<L: Layout>(sources: &Sources<L>, extra_used: &Taps<L>, slot: L::Slot) -> bool {
    sources
        .extras
        .iter()
        .enumerate()
        .any(|(i, e)| e.members.contains(slot) && extra_used[i] >= e.count)
}

/// What `plan` keeps payable of `later`, best first: the most colored and colorless symbols
/// of any one payable cost, then how many costs stay payable, then their symbols in all. An
/// auto-tapper keeps colors open: {U}{U} for Mana Drain rather than {1}{W} for Get Lost and
/// {W} for Oust, of which the two lands left would cast only one anyway. A cost hungry for
/// colors is the one a careless payment strands; a generic one is paid from whatever is left.
///
/// `memo` holds the answers of the rich path's searches for `later` with these `sources`
/// across the plans of one payment ([`super::rich::PaysMemo`]).
pub(super) fn still_payable<L: Layout>(
    sources: &Sources<L>,
    plan: PlanRef<'_, L>,
    later: &[Later<L>],
    memo: &mut super::rich::PaysMemo,
) -> (u32, usize, u32) {
    if later.is_empty() {
        return (0, 0, 0);
    }
    let has_extras = !sources.extras.is_empty();
    let extra_used = if has_extras {
        plan_extra_used::<L>(plan.sequence)
    } else {
        Table::filled(0)
    };
    let groups = sources.units(plan.left, &plan.taps).groups();
    let payable = later.iter().enumerate().filter(|&(id, l)| match l.taps {
        None => {
            groups.pays(l.cost)
                || (has_extras
                    && super::rich::pays_from_state_memo(
                        memo,
                        id,
                        plan.left,
                        sources,
                        &plan.taps,
                        plan.remembered,
                        &extra_used,
                        None,
                        l.cost,
                    )
                    .unwrap_or(true))
        }
        Some(slot) => {
            if sources.taps_slot(&plan.taps, slot)
                || (has_extras && extra_taps_slot(sources, &extra_used, slot))
            {
                return false;
            }
            // The permanent taps for the ability, so it cannot also make mana for it.
            let mut without = plan.taps.clone();
            sources.tap_one(&mut without, slot);
            if sources.units(plan.left, &without).pays(l.cost) {
                return true;
            }
            if !has_extras {
                return false;
            }
            let mut without_extra = extra_used.clone();
            for (i, e) in sources.extras.iter().enumerate() {
                if e.members.contains(slot) {
                    without_extra[i] += 1;
                }
            }
            super::rich::pays_from_state_memo(
                memo,
                id,
                plan.left,
                sources,
                &without,
                plan.remembered,
                &without_extra,
                None,
                l.cost,
            )
            .unwrap_or(true)
        }
    });
    payable.fold((0, 0, 0), |(most, n, all), (_, l)| {
        let symbols = l.cost.symbol_count();
        (most.max(symbols), n + 1, all + symbols)
    })
}

/// What the rest of the turn may ask of the mana a payment leaves (§10): the costs the player
/// might still pay before their sources untap, each once with how many of the player's cards
/// or abilities have it (two Lightning Bolts can both be cast), and the mana of each land they
/// might still play untapped, each distinct one once.
#[derive(Clone, Debug, Default)]
struct Ahead<L: Layout = Small> {
    later: L::Queue<Later<L>, 32>,
    copies: L::Queue<u8, 32>,
    /// A land's kinds of mana and how much it makes.
    lands: L::Queue<(u8, u8), 8>,
}

impl<L: Layout> Ahead<L> {
    fn add(&mut self, cost: ManaCost, taps: Option<L::Slot>) {
        let l = Later {
            cost: cost.with_x(0),
            taps,
        };
        if let Some(i) = self.later.iter().position(|&x| x == l) {
            let n = &mut self.copies.as_mut_slice()[i];
            // Lookahead heuristic copy count; saturating at `u8::MAX` only caps the tiebreaker.
            *n = n.saturating_add(1);
        } else if self.later.push_if_room(l) {
            // Past a fixed layout's capacity, the rest are not considered: a heuristic.
            self.copies.push_bounded(1); // One for each of `later`, in a list as long.
        }
    }
}

/// Whether `player` may still act at sorcery speed before their sources next untap: it is
/// their turn, short of its end step, so a main phase may still come with the stack empty.
///
/// - see [CR 307.1](https://yawgatog.com/resources/magic-rules/#R3071): "A player who has priority
///   may cast a sorcery card from their hand during a main phase of their turn when the stack
///   is empty."
/// - see [CR 502.3](https://yawgatog.com/resources/magic-rules/#R5023): "the active player
///   determines which permanents they control will untap. Then they untap them all
///   simultaneously."
fn sorcery_window<L: Layout>(
    s: &State<L>,
    format: vellum_kernel::format::Format,
    player: Seat,
) -> bool {
    s.turn().active() == player
        && (matches!(
            s.turn().step(),
            TurnStep::PrecombatMain | TurnStep::PostcombatMain
        ) || s
            .later_steps(format)
            .take_while(|(step, _)| *step != TurnStep::Untap)
            .any(|(step, _)| matches!(step, TurnStep::PrecombatMain | TurnStep::PostcombatMain)))
}

/// Whether a land `player` plays now enters untapped, by its face's replacement abilities, as
/// [`event`] decides as it enters
/// (see [CR 614.1c](https://yawgatog.com/resources/magic-rules/#R6141c)): "Effects that read
/// '[This permanent] enters with . . . ,' 'As [this permanent] enters . . . ,' or '[This
/// permanent] enters as . . . ' are replacement effects." One that asks for life enters
/// untapped if the player pays, which is theirs to choose.
fn enters_untapped<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, face: &Face) -> bool {
    face.abilities
        .iter()
        .filter_map(Ability::replacement)
        .all(|r| match r.rewrite {
            Rewrite::EntersTapped | Rewrite::EntersTappedAndAttacking => false,
            Rewrite::EntersTappedUnlessFewLands(n) => few_other_lands(s, player, n),
            Rewrite::EntersTappedUnlessYouControl(n, filter) => {
                controls_at_least(s, t, player, n, filter)
            }
            // Revealing is the player's to choose.
            Rewrite::EntersTappedUnlessRevealOrControl(filter) => {
                controls_at_least(s, t, player, 1, filter) || holds_to_reveal(s, t, player, filter)
            }
            Rewrite::EntersTappedUnlessReveal(filter) => holds_to_reveal(s, t, player, filter),
            Rewrite::None
            | Rewrite::ToZone(_)
            | Rewrite::ToZoneWithCounter(..)
            | Rewrite::ToZoneWithCounters(..)
            | Rewrite::EntersUntapped
            | Rewrite::PlusToken(_)
            | Rewrite::PlusTokenTo(..)
            | Rewrite::PlusTokenEach(_)
            | Rewrite::ReplaceWithTokens(_)
            | Rewrite::EntersWithChoiceOfCounters(_)
            | Rewrite::EntersWithChosenCounters { .. }
            | Rewrite::EntersWithCounterChoice { .. }
            | Rewrite::WinFlips
            | Rewrite::FlipTwoIgnoreOne
            | Rewrite::AdditionalVillainousChoice
            | Rewrite::ExtraSpellCopy
            | Rewrite::ExtraDieIgnoreLowest
            | Rewrite::ExtraDieChooseIgnored
            | Rewrite::AdjustDie { .. }
            | Rewrite::PaidRerollOnce(_)
            | Rewrite::ExchangeDieWithBasePt { .. }
            | Rewrite::ExtraPlanarDie
            | Rewrite::AttachToChosenPlayer
            | Rewrite::BecomeCopyOf { .. }
            | Rewrite::ScryFirst(_)
            | Rewrite::ExploreTwice
            | Rewrite::DrawFirst(_)
            | Rewrite::ExileLinked
            | Rewrite::ExileThenTrigger(_)
            | Rewrite::ExileUntilNextEndStep(_)
            | Rewrite::NoteLifeTotal
            | Rewrite::PayLifeAsEnters
            | Rewrite::PayLifeAsEntersUpTo(_)
            | Rewrite::LoseLifeAsEnters(_)
            | Rewrite::ExileSourceAndSetLife(_)
            | Rewrite::TransformAndSetLifeOrLose(_)
            | Rewrite::DrawInstead
            | Rewrite::LoseThatMuchLife
            | Rewrite::GainNoLife
            | Rewrite::GainThatMuchLife
            | Rewrite::EntersPrepared
            | Rewrite::BecomesDay
            | Rewrite::Sunburst
            | Rewrite::Compleated
            | Rewrite::OrderPlanarTopTwo
            | Rewrite::ThenSacrifice(_)
            | Rewrite::ForEach { .. }
            | Rewrite::Tribute(_)
            | Rewrite::EntersUnderChosenOpponent
            | Rewrite::EntersUnder(_)
            | Rewrite::EntersAttachedToChosen(_)
            | Rewrite::MayAttachTo(_)
            | Rewrite::ChoosePermanent { .. }
            | Rewrite::ExchangeRulesTextWithChosen(_)
            | Rewrite::PutCounterOnControlled { .. }
            | Rewrite::LookAtHand(_)
            | Rewrite::NameFromHands(..)
            | Rewrite::MayAddCounter { .. }
            | Rewrite::EntersTappedUnlessPayLife(_)
            | Rewrite::EnterTappedForCounters(..)
            | Rewrite::RevealOrControlCounter { .. }
            | Rewrite::ReturnToBattlefield
            | Rewrite::EntersWithCounters(..)
            | Rewrite::EnterWithRolledCounters(_)
            | Rewrite::EnterWithRolledBasePt { .. }
            | Rewrite::EntersWithCountersAs(..)
            | Rewrite::WithEachCounterKindOn(_)
            | Rewrite::EnterModified(_)
            | Rewrite::EntersWithCountersAnd(..)
            | Rewrite::EntersWithCountersAndAbility(..)
            | Rewrite::Instead
            | Rewrite::MaySkipStepForLife(_)
            | Rewrite::ToHandRevealedUnplayable
            | Rewrite::MayInstead
            | Rewrite::ToLibraryBottom
            | Rewrite::MayToLibraryTop
            | Rewrite::Also
            | Rewrite::Dredge(_)
            | Rewrite::Choose(..)
            | Rewrite::ChooseByOpponent(_)
            | Rewrite::ChooseOpponentSecretly
            | Rewrite::ChooseNamesWithOpponent { .. }
            | Rewrite::ChooseRandomNumber { .. }
            | Rewrite::ChooseCard(_)
            | Rewrite::ChooseSharedCardType(_)
            | Rewrite::ChooseKeywords { .. }
            | Rewrite::MaySkipTurnToUntap
            | Rewrite::SkipExtraTurn
            | Rewrite::SplitOpponentDraw
            | Rewrite::DrawFromBottom
            | Rewrite::ExileAndTakeTurn
            | Rewrite::RemoveCounterToUntap(_)
            | Rewrite::RemoveAllCountersInsteadOfUntapping(_)
            | Rewrite::Multiply(_)
            | Rewrite::MayCreateCopiesOf(_)
            | Rewrite::FirstTokensAsChosenCopies(_)
            | Rewrite::Madness
            | Rewrite::RevealAndPutOnBottom
            | Rewrite::RevealAndShuffleIntoLibrary
            | Rewrite::ShuffleIntoLibrary
            | Rewrite::DealtTo(_)
            | Rewrite::DealtToItsController
            | Rewrite::RedirectNext { .. }
            | Rewrite::RedirectNextEvent { .. }
            | Rewrite::RedirectAllFrom { .. }
            | Rewrite::RedirectNextToController { .. }
            | Rewrite::RedirectAllToController
            | Rewrite::DealtToPlayer(_)
            | Rewrite::AlsoDealtToController
            | Rewrite::RemoveCountersInstead(_)
            | Rewrite::MayBeDealtToYou
            | Rewrite::SetDamage(_)
            | Rewrite::MultiplyNext { .. }
            | Rewrite::PreventAll
            | Rewrite::PreventAndAddCounters(_)
            | Rewrite::PreventAndPutCounter(_)
            | Rewrite::PreventAndRemoveOneCounter(_)
            | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
            | Rewrite::InsteadDamagedPlayerMills
            | Rewrite::InsteadDamagedPlayerExiles
            | Rewrite::CountersOnThisAndDamagedPlayerMills(_)
            | Rewrite::DestroyInsteadOnce
            | Rewrite::InsteadSacrificePermanents
            | Rewrite::DealAndClearPriorDamage
            | Rewrite::PreventAndRemoveCounters(..)
            | Rewrite::PreventAndRemoveUpTo(_)
            | Rewrite::PreventOnePerCounterRemoved(_)
            | Rewrite::PreventRemoveAndCreateTokens(..)
            | Rewrite::PreventRemoveAndDistribute { .. }
            | Rewrite::PreventAndTrigger(_)
            | Rewrite::PreventAndMill(_)
            | Rewrite::MayCreateInstead(_)
            | Rewrite::CreateInstead(_)
            | Rewrite::PreventAndMillTimes { .. }
            | Rewrite::PreventAndBothDrawHalf
            | Rewrite::PreventAndSourceControllerDraws
            | Rewrite::PreventAndGiveToOpponent
            | Rewrite::Regenerate
            | Rewrite::PreventHalfRoundedUp
            | Rewrite::PreventAndExileTop
            | Rewrite::ExileGraveyardOrLose
            | Rewrite::PreventAndExileFromGraveyard
            | Rewrite::PreventAndGainLife
            | Rewrite::PreventAndAddCountersToDamaged(_)
            | Rewrite::PreventAndCreateTokens(_)
            | Rewrite::PreventAndShuffleIntoLibrary
            | Rewrite::ExileAndMayPlayFree
            | Rewrite::LeaveOneLoyalty
            | Rewrite::Prevent(_)
            | Rewrite::PreventCounted(_)
            | Rewrite::PreventCountedPerSource(_)
            | Rewrite::MayPreventCounted(_)
            | Rewrite::PreventAllBut(_)
            | Rewrite::PreventAllIfAtMost(_)
            | Rewrite::AtMost(_)
            | Rewrite::DealtToSourceController
            | Rewrite::PreventAllIfSharesColor
            | Rewrite::CreateUnder(_)
            | Rewrite::HalveRoundedDown
            | Rewrite::EnterAsCopyOf(_)
            | Rewrite::DamageLifeFloor(_)
            | Rewrite::Minus(_)
            | Rewrite::AsCounters(_)
            | Rewrite::AsCountersOnThis(_)
            | Rewrite::SearchTop(_)
            | Rewrite::MayRevealToLibraryTop
            | Rewrite::EffectDiscardToTop
            | Rewrite::PlusAmount(_)
            | Rewrite::AtLeast(_)
            | Rewrite::Plus(_)
            | Rewrite::OneThenChangeRule
            | Rewrite::EntersUnless { .. }
            | Rewrite::SacrificeAllFirst(_)
            | Rewrite::EntersAsFlippedForm(_)
            | Rewrite::EntersAsForm(_)
            | Rewrite::EnterAsCopy { .. }
            | Rewrite::EnterAsCopyWithCounter { .. }
            | Rewrite::EnterAsCopyGaining { .. }
            | Rewrite::EnterAsCopyThenGain { .. }
            | Rewrite::EnterAsCopyWithCounters { .. }
            | Rewrite::CopyOneExilePair { .. }
            | Rewrite::EnterAsCopyWithCopiedCounters { .. } => true,
        })
}

/// Whether an effect has the land in `slot` enter untapped if `player` plays its face `face`
/// ("Lands you control enter untapped."), for the plan of mana: one it can't work out in the
/// room it has counts as none.
fn told_to_untap<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: crate::card::FaceIx,
) -> bool {
    use crate::replacement::event::Entry;
    let entry = Entry {
        face,
        controller: Some(player),
        ..Entry::default()
    };
    crate::replacement::told_to_enter_untapped(s, t, slot, entry).unwrap_or(false)
}

/// The zone a land in the player's own hand is played from.
const OWN_HAND: (vellum_card::Zone, bool) = (vellum_card::Zone::Hand, true);

/// What the rest of the turn may ask of `player`'s mana (§10): the mana costs of the cards in
/// their hand and those they may cast under a permission, and the activation costs of their
/// permanents' abilities, those that need sorcery speed only while [`sorcery_window`] allows;
/// and the lands in their hand, while they may still play one this turn.
///
/// See [CR 305.2](https://yawgatog.com/resources/magic-rules/#R3052): "A player can normally play
/// one land during their turn; however, continuous effects may increase this number."
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face a card in hand may be cast as"
)]
fn ahead<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Ahead<L> {
    let mut ahead: Ahead<L> = Ahead::default();
    let sorcery = sorcery_window(s, t.format(), player);
    let land_drop = sorcery
        && u32::from(s.player(player).lands_played())
            < crate::continuous::land_plays::land_plays(s, t, player)
        && !rule_change::prohibits_play_land_from_zone(s, t, player, OWN_HAND);
    // A transforming card's back face is cast only for its front's More Than Meets the Eye cost
    // ([`Face::converted_cost`]): "A double-faced spell is cast with its
    // front face up by default" (see [CR 712.8](https://yawgatog.com/resources/magic-rules/#R7128)).
    // A land is played, not cast (see [CR 305.1](https://yawgatog.com/resources/magic-rules/#R3051)).
    let castable = |slot: L::Slot, face: &Face| {
        face.playable()
            && !face.types.intersects(Types::LAND)
            && (sorcery || instant_speed(s, t, slot, face, player))
    };
    let activatable = |a: &Ability| match a.timing() {
        Timing::Instant => true,
        Timing::YourTurn => s.turn().active() == player,
        Timing::YourUpkeep => {
            s.turn().active() == player && s.turn().step() == vellum_kernel::state::TurnStep::Upkeep
        }
        // A mana ability with this timing is not one a payment may activate.
        Timing::Sorcery => {
            a.kind() != AbilityKind::Mana
                && (sorcery || rule_change::equips_as_instant(s, t, player, a))
        }
        Timing::AsInstant => sorcery,
        // A special action, which makes no mana (see CR 116.2f).
        Timing::AsCastable => false,
    };
    // The hand by card, not by slot: the search for costs payable together is bounded, so
    // the order it meets the costs in can decide, and the slots are where the game's
    // randomness dealt the cards.
    let spends = rule_change::spends_for_anything(s, t, player);
    let hand = s.hand_by_definition(player);
    for (slot, card) in (hand.iter()).filter_map(|&slot| Some((slot, s.card_behind(slot)?))) {
        let def = t.def(card);
        for f in def.face_ixs() {
            let face = def.face(f);
            if castable(slot, face) {
                // One cast converted has no mana cost of its own (see CR 702.162a).
                let cost = face.converted_cost().unwrap_or(face.cost);
                ahead.add(spends.matched(cost), None);
            }
            if land_drop
                && face.playable()
                && face.types.intersects(Types::LAND)
                && !rule_change::plays_a_prohibited_name(s, t, player, slot, f)
                && (enters_untapped(s, t, player, face) || told_to_untap(s, t, player, slot, f))
                && let ManaFace::Plain { kinds, amount, .. } = t.facts(card, f).mana
                && !ahead.lands.iter().any(|&l| l == (kinds, amount))
            {
                ahead.lands.push_if_room((kinds, amount)); // A heuristic's sample.
            }
            for a in face.abilities {
                if a.kind() == AbilityKind::Activated
                    && a.cost().does(CostAction::Discard)
                    && activatable(a)
                {
                    ahead.add(spends.matched(a.cost().mana), None);
                }
            }
        }
    }
    for p in rule_change::usable_permissions(s, t, player) {
        // Only a card is cast (see CR 601.2a).
        let Some(def) = s.card_def(t, p.card.slot) else {
            continue;
        };
        // An increase that the right target takes off is not sure to be paid.
        let more = if p.terms.increase > 0 && t.def(p.source).permit_costs_more_unless().is_some() {
            0
        } else {
            p.terms.increase
        };
        for face_index in def.face_ixs() {
            let face = def.face(face_index);
            if crate::casting::allows_face(s, t, &p.terms, p.card.slot, face_index)
                && castable(p.card.slot, face)
            {
                // Bound the estimated cost by the generic field of a printed mana cost.
                let cost = face.cost.map_generic(|n| n.saturating_add(more));
                ahead.add(spends.matched(cost), None);
            }
        }
    }
    // The cards a permanent exiled and lets the player cast, but not one it asks life for.
    let exiled = s.unstacked(crate::casting::spells_in_exile(s, t, player));
    ahead = exiled.fold(ahead, |mut ahead, slot| {
        if crate::casting::life_cost_for_mana(s, t, player, slot, crate::card::FaceIx::FRONT)
            .is_some()
        {
            return ahead;
        }
        for face in s.card_def(t, slot).into_iter().flat_map(|def| def.faces) {
            if castable(slot, face) {
                ahead.add(spends.matched(face.cost), None);
            }
        }
        ahead
    });
    let free = |slot, a: &Ability| rule_change::pays_nothing(s, t, player, slot, a);
    for (slot, ability, a, taps) in
        activations(s, t, player).filter(|&(slot, _, a, _)| activatable(a) && !free(slot, a))
    {
        let cost = crate::continuous::ability_cost::reduced_mana(s, t, player, slot, a);
        let spends = rule_change::spends_on_ability(s, t, player, slot, ability);
        for cost in spends.ways(spends.matched(cost)) {
            ahead.add(cost, taps);
        }
    }
    ahead
}

/// Chooses among payments using the human player's lookahead, with the caller's
/// remaining spell costs and no hypothetical land plays or activated abilities.
pub(super) fn fixed_plan(
    cost: ManaCost,
    pool: [u32; super::KINDS],
    sources: &Sources<crate::layout::Large>,
    later: &[ManaCost],
    creatures: &Taps<crate::layout::Large>,
) -> Result<Option<Plan<crate::layout::Large>>, Full> {
    let mut ahead = Ahead::default();
    for &cost in later {
        ahead.add(cost, None);
    }
    let mut best = None;
    let mut memo = Memo::default();
    each_plan(cost, pool.map(u64::from), sources, &mut |plan| {
        let score = outlook(
            sources,
            PlanRef::plain(plan),
            &ahead,
            creatures,
            &Table::filled(0),
            &mut memo,
        );
        if best.as_ref().is_none_or(|(old, _)| score > *old) {
            best = Some((score, plan.clone()));
        }
        true
    })?;
    Ok(best.map(|(_, plan)| plan))
}

/// The human's payment ([`crate::Profile::taps_mana`]): each of the plans `kept` offers, as
/// another player's, replaced by the way to pay `cost` leaving the same remainder and
/// sacrificing as many sources whose [`Outlook`] over the rest of the turn is best. Which
/// plans a payment offers stays the same under either profile, so a decision offered to the
/// human reads the same to a search that clears it; only which sources each taps changes.
/// `by_outcome` says that `accepted` takes or refuses a plan whatever order of mana abilities it
/// makes, as an outlook ranks one.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn looking_ahead<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    sources: &Sources<L>,
    kept: &mut Plans<L>,
    by_outcome: bool,
    accepted: &mut dyn FnMut(PlanRef<'_, L>) -> bool,
) -> Result<(), Full> {
    let ahead = ahead(s, t, player);
    let mut creatures: Taps<L> = Table::filled(0);
    for (i, c) in sources.classes().iter().enumerate() {
        // A card in a hand that makes mana there is no creature that could attack or block.
        if c.is_hand() {
            continue;
        }
        let creatures_of = c
            .members
            .filter(|m| s.derived(m).types.intersects(Types::CREATURE));
        creatures[i] = u8::try_from(creatures_of.one_per_stack().count()).unwrap_or(u8::MAX);
    }
    let mut extra_creatures: Taps<L> = Table::filled(0);
    for (i, e) in sources.extras.iter().enumerate() {
        // Nor is a card in a graveyard that makes mana there.
        let creatures_of = e.members.filter(|m| {
            s.object(m).on_battlefield() && s.derived(m).types.intersects(Types::CREATURE)
        });
        extra_creatures[i] = u8::try_from(creatures_of.one_per_stack().count()).unwrap_or(u8::MAX);
    }
    let mut memo = Memo::default();
    let mut best: L::Queue<Outlook, 64> = Default::default();
    for k in kept.iter() {
        best.push(outlook(
            sources,
            k,
            &ahead,
            &creatures,
            &extra_creatures,
            &mut memo,
        ))?;
    }
    let mut consider = |plan: &Plan<L>, sequence: Option<Sequence<L::Mana>>| {
        let p = PlanRef {
            plan,
            sequence: sequence.as_ref(),
        };
        let outcome = sources.outcome(p);
        let same = kept
            .iter()
            .position(|k| k.left == p.left && sources.outcome(k) == outcome);
        if let Some(i) = same
            // The same mana from the sources that the spell counts, if it counts any.
            && (kept.get(i)).is_none_or(|k| {
                let total = cost.total(0);
                sources.gained(p, total) >= sources.gained(k, total)
            })
        {
            let o = outlook(sources, p, &ahead, &creatures, &extra_creatures, &mut memo);
            if o > best.as_slice()[i] && accepted(p) {
                best.as_mut_slice()[i] = o;
                kept.replace(i, plan.clone(), sequence);
            }
        }
    };
    each_plan(cost, sources.pool(s, player), sources, &mut |p| {
        consider(p, None);
        true
    })?;
    if !sources.extras.is_empty() {
        let judging = (by_outcome, true);
        super::rich::each_plan(
            s,
            t,
            player,
            cost,
            sources,
            judging,
            &mut |plan, sequence| {
                consider(&plan, Some(sequence));
                true
            },
        )?;
    }
    Ok(())
}
