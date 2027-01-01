//! Whether a step, a resolution or a payment may meet the choice of cards to exile for damage, or
//! whether a step or a resolution may meet the choice of a card with miracle or dredge, each
//! of which asks only as a card is drawn ([`super::step_may_ask`],
//! [`super::resolution_may_ask`]).
//!
//! Implements: none. Narrows when its parent module's replacement choices can come up.

use crate::card::{Ability, Drawers, Rewrite};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{ReplacementKind, Sink};
use crate::state::{Count, StackEntry, State, TurnStep, Zone, ZoneKey};
use crate::table::{Capability, GameTable};
use vellum_kernel::Number as _;
use vellum_kernel::rule_changes::RuleKind;

/// [`super::step_may_ask`] for a card with dredge, which asks whether to dredge it instead of a draw
/// only from its owner's graveyard, with enough cards in their library
/// ([`super::dredges`]; see [CR 702.52a]: "As long as you have at least N cards in your
/// library, if you would draw a card, you may instead mill N cards and return this card from
/// your graveyard to your hand"). The only turn-based action that draws is the draw step's
/// (see [CR 504.1]: "First, the active player draws a card."), and it draws first, before
/// anything could put a card with dredge into that graveyard. So the draw step asks only when
/// such a card is in the active player's graveyard now, or when a replacement may change how
/// many cards are drawn or a replay of a save may bind another card to the slot drawn. The
/// untap step may ask, because the steps after it begin in the same run (see CR 502.4).
///
/// [CR 702.52a]: https://yawgatog.com/resources/magic-rules/#R70252a
/// [CR 504.1]: https://yawgatog.com/resources/magic-rules/#R5041
#[cold]
#[inline(never)]
pub(super) fn dredge_may_ask_in_step<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
) -> bool {
    match s.turn().step() {
        TurnStep::Untap => true,
        TurnStep::Draw => {
            t.replaces_any().replaces(ReplacementKind::DrawCount)
                || others_draw(t)
                || crate::chance::replaying(sink)
                || !super::dredges(s, t, s.turn().active()).is_empty()
        }
        TurnStep::Upkeep
        | TurnStep::PrecombatMain
        | TurnStep::BeginningOfCombat
        | TurnStep::DeclareAttackers
        | TurnStep::DeclareBlockers
        | TurnStep::FirstStrikeDamage
        | TurnStep::CombatDamage
        | TurnStep::EndOfCombat
        | TurnStep::PostcombatMain
        | TurnStep::End
        | TurnStep::Cleanup => false,
    }
}

/// Whether players other than the active one may draw in a draw step, after the active player's
/// draw, by a rule such as "You draw a card during each opponent's draw step."
/// ([`RuleKind::DrawsInOthersStep`]): any of them may have a card that asks.
fn others_draw(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::DrawsInOthersStep).is_empty()
}

/// [`super::step_may_ask`] for a card with miracle.
#[cold]
#[inline(never)]
pub(super) fn miracle_may_ask_in_step<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
) -> bool {
    match s.turn().step() {
        TurnStep::Untap => true,
        TurnStep::Draw => {
            t.replaces_any().replaces(ReplacementKind::DrawCount)
                || others_draw(t)
                || crate::chance::replaying(sink)
                || crate::keywords::miracle::may_ask_on_next_draw(s, t, s.turn().active())
        }
        TurnStep::Upkeep
        | TurnStep::PrecombatMain
        | TurnStep::BeginningOfCombat
        | TurnStep::DeclareAttackers
        | TurnStep::DeclareBlockers
        | TurnStep::FirstStrikeDamage
        | TurnStep::CombatDamage
        | TurnStep::EndOfCombat
        | TurnStep::PostcombatMain
        | TurnStep::End
        | TurnStep::Cleanup => false,
    }
}

/// Whether resolving `entry`, whose body is `ability`, may ask whether to reveal a card with
/// miracle as it is drawn ([`crate::keywords::miracle::as_drawn`]). That is asked only of a
/// player drawing the first card they draw this turn (see CR 702.94a: "if it's the first card
/// you've drawn this turn"). So a body that makes no player draw cannot ask, and neither can
/// one in which only its controller draws ("you draw") once that player has drawn this turn.
/// A replacement of draws whose instructions may make another player draw
/// ([`ReplacementKind::DrawInstructions`]) makes every resolution run on the copy already, and
/// one that has a player win or lose instead draws no card. A permanent
/// spell (`ability` is `None`) draws nothing as it resolves.
#[inline]
pub(super) fn miracle_may_ask<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ability: Option<&Ability>,
) -> bool {
    match ability.map_or(Drawers::Nobody, Ability::drawers) {
        Drawers::Nobody => false,
        Drawers::Controller => {
            s.counted(
                t,
                Count::CardsDrawn,
                vellum_card::Span::ThisTurn,
                entry.controller(),
            )
            .to_i64()
                == 0
        }
        Drawers::Anyone => true,
    }
}

/// Whether resolving a body, `ability`, may ask whether to dredge a card instead of a draw
/// (see [CR 702.52a]: "if you would draw a card, you may instead mill N cards and return this
/// card from your graveyard to your hand"). A body that makes no player draw cannot ask. One
/// that does may, whatever is in the graveyards now: it may put a card with dredge there before
/// it draws, as "Mill two cards, then draw a card" does. A permanent spell (`ability` is
/// `None`) draws nothing as it resolves.
///
/// [CR 702.52a]: https://yawgatog.com/resources/magic-rules/#R70252a
#[inline]
pub(super) fn dredge_may_ask(ability: Option<&Ability>) -> bool {
    ability.is_some_and(|a| a.drawers() != Drawers::Nobody)
}

/// Whether a permanent now has damage dealt to it replaced with sacrifices
/// ([`Rewrite::InsteadSacrificePermanents`]).
pub(crate) fn sacrifices_for_damage<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    super::replacements(s, t, ReplacementKind::Damage, |_, _, r| {
        (r.rewrite == Rewrite::InsteadSacrificePermanents).then_some(())
    })
    .next()
    .is_some()
}

/// Whether damage dealt to `player` now may ask which cards to exile from their graveyard for it
/// ([`Rewrite::PreventAndExileFromGraveyard`], [`Rewrite::ExileGraveyardOrLose`]), or, once
/// redirected to a permanent, which permanents to sacrifice instead of it
/// ([`Rewrite::InsteadSacrificePermanents`]), or life they gain
/// may have them draw cards instead ([`Rewrite::DrawInstead`]), which may ask what any draw does, or
/// cards they mill may meet both an effect that multiplies and one that adds. An
/// action that pays with a mana ability that damages its controller or has them gain life then runs
/// where it can stop for the answer (`engine::mana_action`), as every step and resolution of such a
/// game does. A graveyard of one card leaves nothing to choose.
#[inline]
pub(crate) fn replaced_payment_may_ask<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> bool {
    s.replacing().is_some_and(|r| {
        r.replaces_any([
            ReplacementKind::Damage,
            ReplacementKind::LifeGainPlus,
            ReplacementKind::MillTimes,
        ])
    }) && replaces_payment(s, t, player)
}

/// [`replaced_payment_may_ask`] while some permanent replaces damage, life gains or milling, out of
/// line.
#[cold]
#[inline(never)]
fn replaces_payment<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    let says = |kind, wanted: fn(Rewrite) -> bool| {
        super::replacements(s, t, kind, |slot, _, r| {
            (wanted(r.rewrite) && s.controller(slot) == player).then_some(())
        })
        .next()
        .is_some()
    };
    // Damage may be redirected to a permanent of any player (see CR 614.9).
    let sacrifices = sacrifices_for_damage(s, t);
    let cards = s.only_cards(s.zone(ZoneKey::Of(player, Zone::Graveyard)));
    sacrifices
        || super::amounts::mill_order_matters(s, t, player)
        || s.unstacked(cards).count() > 1
            && says(ReplacementKind::Damage, |rewrite| {
                matches!(
                    rewrite,
                    Rewrite::PreventAndExileFromGraveyard | Rewrite::ExileGraveyardOrLose
                )
            })
        || says(ReplacementKind::LifeGain, |rewrite| {
            matches!(rewrite, Rewrite::DrawInstead)
        })
}

/// Whether damage dealt to a player now may have the controller of a permanent asked whether to
/// prevent some of it ([`vellum_card::Rewrite::MayPreventCounted`]), whoever would be dealt it, or
/// damage dealt to a permanent may have a player asked whether to be dealt it instead
/// ([`vellum_card::Rewrite::MayBeDealtToYou`]) or which opponent gains control of that permanent
/// ([`vellum_card::Rewrite::PreventAndGiveToOpponent`]). An
/// action that pays with a mana ability that deals damage then runs where it can stop, as for
/// [`replaced_payment_may_ask`].
#[inline]
pub(crate) fn prevention_may_ask<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    s.replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::Damage))
        && some_may_prevent(s, t)
        || super::may_take_damage(s, t)
}

/// [`prevention_may_ask`] while some permanent replaces damage, out of line.
#[cold]
#[inline(never)]
fn some_may_prevent<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    super::replacements(s, t, ReplacementKind::Damage, |_, _, r| {
        matches!(
            r.rewrite,
            vellum_card::Rewrite::MayPreventCounted(_)
                | vellum_card::Rewrite::PreventAndGiveToOpponent
        )
        .then_some(())
    })
    .next()
    .is_some()
}

/// Whether a die rolled for a cost now may ask which roll to ignore or whether to pay to change a
/// result: some effect waits for a roll, or a permanent offers the change. An action that may roll one
/// then runs where it can stop, as for [`replaced_payment_may_ask`]. One AND in a game with no such
/// card.
#[inline]
pub(crate) fn roll_may_ask<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    super::chance::may_choose(t)
        && (s.has_lasting_replacements()
            || s.replacing()
                .is_some_and(|r| r.replaces(ReplacementKind::DieChoice)))
}

/// Whether a permanent put into a graveyard now may ask its controller whether it goes on top of its
/// owner's library instead ([`Rewrite::MayToLibraryTop`]), because one has that ability, or which of
/// two effects exiles it, where one in force returns it later ([`Rewrite::ExileUntilNextEndStep`]). An
/// action that sacrifices a permanent for a cost, or the choice of the legend rule, then runs where it
/// can stop, as for [`replaced_payment_may_ask`]. One AND
/// in a game with no such card.
#[inline]
pub(crate) fn death_may_ask<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    s.has_lasting_replacements() && t.replaces_any().replaces(ReplacementKind::MoveChoice)
        || t.can(Capability::MayDieOntoLibrary)
            && s.replacing()
                .is_some_and(|r| r.replaces(ReplacementKind::MoveChoice))
            && some_may_go_on_top(s, t)
}

/// [`death_may_ask`] while some permanent has a choice of where one goes, out of line.
#[cold]
#[inline(never)]
fn some_may_go_on_top<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    super::replacements(s, t, ReplacementKind::Move, |_, _, r| {
        (r.rewrite == Rewrite::MayToLibraryTop).then_some(())
    })
    .next()
    .is_some()
}

/// [`super::resolution_may_ask`] for a spell that an effect plots, exiles, returns later or puts into a hand as it
/// resolves: with another replacement of where the spell goes, its controller chooses one (see CR 616.1).
/// And for one that an effect lets a player exile as it resolves, which asks that player.
pub(super) fn exile_may_ask<L: Layout>(s: &State<L>, entry: &StackEntry<L>) -> bool {
    entry.spell().is_some_and(|spell| {
        s.plots_as_resolves(spell).is_some()
            || s.returns_as_resolves(spell).is_some()
            || s.to_hand_as_resolves(spell).is_some()
            || s.exiled_with_counters_as_resolves(spell).next().is_some()
            || s.exile_offered_to(spell).is_some()
            || s.exilers_as_resolves(spell.slot).next().is_some()
    })
}
