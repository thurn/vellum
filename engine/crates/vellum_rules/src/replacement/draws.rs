//! Replacement effects of permanents' static abilities that replace a draw ([`Replaced::Draw`]):
//! which apply to a draw, and the drawing player's choice among them ([CR 616.1]). Dredge,
//! which works from a graveyard, is [`dredge`].
//!
//! Implements: CR 614.11, CR 702.52a
//!
//! [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161

use vellum_card::prompt::Purpose;
use vellum_card::{Behavior, Draws, Duration, Effect, Players, Prompt};

use super::{MOST, answer};
use crate::bitboard::Bitboard;
use crate::card::{
    Ability, AbilityIx, FaceAbility, FaceIx, ObjectAbility, Replaced, Replacement, Rewrite,
};
use crate::continuous::layers;
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::{Fixed, Full};
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
#[cfg(doc)]
use crate::replacement::event::Sink;
use crate::replacement::event::{LossCause, Reason, ReplacementKind};
use crate::state::{
    Affects, Continuous, Count, NextDraw, NextDrawAt, NextDrawReads, ObjectRef, State, TurnStep,
    Zone, ZoneKey,
};
use crate::table::GameTable;
use crate::{actions, zones};
use vellum_kernel::reference::Permanent;
use vellum_kernel::replacement;

/// A replacement of draws by a static ability of a permanent ([`Replaced::Draw`]) that applies
/// to a draw: the permanent, the ability's place among the permanent's abilities (one of a card
/// under a merged permanent among them), the ability and the permanent's controller, for whom
/// the players it names are read (see CR 109.5).
#[derive(Clone, Copy, Debug)]
pub(crate) struct DrawReplacement<L: Layout> {
    pub permanent: Permanent<L>,
    pub index: ObjectAbility,
    pub ability: &'static crate::card::Ability,
    pub controller: Seat,
}

impl<L: Layout> DrawReplacement<L> {
    /// Whether applying `other` instead would do the same: the same ability of the same
    /// card, controlled by the same player. Which of two Chains of the same player's applies
    /// first makes no difference, since the other then applies to the draw that replaced it.
    fn same_as(&self, other: &Self) -> bool {
        std::ptr::eq(self.ability, other.ability) && self.controller == other.controller
    }

    /// What the rules record as having applied ([`Sink::applied`]).
    pub fn applied(&self) -> (ObjectRef<L>, ObjectAbility) {
        (self.permanent.into(), self.index)
    }

    /// Whether the player who would draw may decline it.
    fn is_optional(&self) -> bool {
        matches!(
            self.ability.replacement(),
            Some(Replacement {
                rewrite: Rewrite::MayInstead,
                ..
            })
        )
    }

    /// Asks `player` whether this optional replacement replaces their draw (see CR 614.1a).
    #[cold]
    #[inline(never)]
    fn accepted(&self, game: &mut Game<'_, L>, player: Seat) -> Result<bool, Full> {
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        options.push(Opt::Yes)?;
        options.push(Opt::No)?;
        let d = Decision::options(
            player,
            DecisionKind::YesNo,
            options,
            Prompt::new(Purpose::May),
        )
        .about(Bitboard::single(self.permanent.slot()));
        let answered = answer(game.state, game.sink, &d)?;
        Ok(d.candidates.option(answered) == Some(Opt::Yes))
    }

    /// The card whose ability it is, that card's face and the ability's index on it
    /// ([`ability_card`]). One that another object grants the permanent is printed among the grants of
    /// that object's card.
    pub fn card(&self, s: &State<L>, t: &GameTable) -> (L::Card, FaceIx, FaceAbility) {
        let slot = self.permanent.slot();
        if let ObjectAbility::Granted(k) = self.index {
            let grant = (s.granted_ability(slot, k)).expect("the ability that replaces the draw");
            let (face, index) = grant.printed(t);
            return (grant.card, face, FaceAbility::Grant(index));
        }
        let (card, face, index) = ability_card(s, t, slot, self.index);
        (card, face, FaceAbility::Own(index))
    }

    /// Who caused what happens instead, should it end the game: the permanent, and the card
    /// whose ability it is ([`DrawReplacement::card`]).
    pub fn cause(&self, s: &State<L>, t: &GameTable) -> LossCause<L> {
        let (card, face, index) = self.card(s, t);
        LossCause::Effect {
            source: Some(self.permanent.into()),
            card,
            face,
            ability: Some(index),
        }
    }
}

/// Context of a draw caused by a cycling ability (see CR 702.29a): the card's object reference
/// when activated (for "another" checks, see CR 400.7), its current object reference (for
/// [`vellum_card::Objects::TriggeredOn`]), and whether its cycled face was a land.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CycledDraw<L: Layout> {
    pub original: ObjectRef<L>,
    pub current: ObjectRef<L>,
    pub is_land: bool,
}

/// What happens instead of a draw.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DrawnInstead<L: Layout> {
    /// What a static ability of a permanent says.
    Static(DrawReplacement<L>),
    /// What a resolved spell or ability said of the player's next draw, or of each of their draws
    /// for a time ([`Effect::ReplaceNextDraw`]).
    Next(NextDrawAt<L>),
}

impl<L: Layout> DrawnInstead<L> {
    /// Whether applying `other` instead would do the same ([`DrawReplacement::same_as`]). Two
    /// effects of the same instruction and the same player are alike: the one left replaces the
    /// draw after this one.
    fn same_as(&self, other: &Self) -> bool {
        match (self, other) {
            (DrawnInstead::Static(a), DrawnInstead::Static(b)) => a.same_as(b),
            (DrawnInstead::Next(a), DrawnInstead::Next(b)) => {
                let of = |r: &NextDrawAt<L>| {
                    let i = r.instead;
                    (
                        r.source,
                        i.you,
                        i.face,
                        i.ability,
                        i.part,
                        i.each_draw,
                        i.reads,
                    )
                };
                of(a) == of(b)
            }
            (DrawnInstead::Static(_), DrawnInstead::Next(_))
            | (DrawnInstead::Next(_), DrawnInstead::Static(_)) => false,
        }
    }

    /// The object the player choosing an order is shown for it: the permanent, or the card of
    /// the resolved effect while it is in a public zone.
    fn shown(&self, s: &State<L>, t: &GameTable) -> Result<Option<L::Slot>, Full> {
        match self {
            DrawnInstead::Static(r) => Ok(Some(r.permanent.slot())),
            DrawnInstead::Next(r) => super::damage::shown_of(s, t, r.source, Some(r.instead.you)),
        }
    }

    /// The target of the spell or ability that made it ([`NextDraw::target`]), as the option that
    /// tells it from another of the same card. Without a target it is the permanent whose ability made
    /// it, since two permanents may be of the same card. None once that has left.
    fn aimed(&self, s: &State<L>) -> Option<Opt<L>> {
        let DrawnInstead::Next(next) = self else {
            return None;
        };
        let Some(target) = next.instead.target() else {
            let by = next.instead.by?;
            return s.permanent(by).is_some().then_some(Opt::Object(by.slot));
        };
        match target {
            Affects::Player(player) => {
                (s.players().contains(player)).then_some(Opt::Player(player))
            }
            Affects::Object { slot, incarnation } => s
                .is_current(ObjectRef { slot, incarnation })
                .then_some(Opt::Object(slot)),
            Affects::Set(_) | Affects::Game => None,
        }
    }
}

/// [`Effect::ReplaceNextDraw`]: starts one effect for each player `effect` names, which replaces the
/// first card they would draw this turn with what it says, or each card they would draw while it
/// lasts. The player who controls the spell or ability
/// stays "you" in it, whatever becomes of its source.
#[cold]
#[inline(never)]
pub(crate) fn next_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
) -> Result<Outcome<L>, Full> {
    let &Effect::ReplaceNextDraw {
        player: players,
        instead,
        lasting,
    } = effect
    else {
        unreachable!("only a replacement of draws comes here");
    };
    let entry = &run.resolution().entry;
    let (by, you, x) = (entry.object(), entry.controller(), entry.x);
    let (card, face, ability) = run.resolution().text();
    // Only the first is kept: no instruction of a replaced draw names a second.
    let target = entry.targets.as_slice().first().and_then(|target| {
        (target.as_player().map(Affects::Player)).or_else(|| {
            (target.as_object()).map(|object| Affects::Object {
                slot: object.slot,
                incarnation: object.incarnation,
            })
        })
    });
    debug_assert!(
        target.is_none() || x == L::Count::default(),
        "no card's replaced draw keeps both a target and an X"
    );
    let reads = target.map_or(NextDrawReads::X(x), NextDrawReads::Target);
    let part = super::damage::ability_of(run.game().table, card, face, ability)
        .and_then(|ability| ability.next_draw_part(instead))
        .expect("the instruction is in the ability it came from");
    let duration = crate::continuous::lasting(lasting.unwrap_or(Duration::EndOfTurn), you);
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let next = NextDraw {
            by,
            you,
            face,
            ability,
            part,
            each_draw: lasting.is_some(),
            reads,
        };
        crate::continuous::start(
            game,
            resolution,
            Continuous::NextDraw(player, next),
            duration,
        )?;
    }
    Outcome::of(Bitboard::EMPTY, 1)
}

/// The card whose replacement ability `index` of the permanent in `slot` is, that card's face and
/// the ability's index on it: the permanent's face that is up, or, for an ability of a card under
/// a merged permanent, that card (see [CR 702.140e]): "A mutated permanent has all abilities of
/// each card and token that represents it."
///
/// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
pub(crate) fn ability_card<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    index: ObjectAbility,
) -> (L::Card, FaceIx, AbilityIx) {
    if let Some((card, face, index, _)) = s.merged_ability(t, slot, index) {
        return (card, face, index);
    }
    let ObjectAbility::Own(index) = index else {
        unreachable!("no other granted replacement effect names its card");
    };
    let (card, face) = s.definition(slot).record(t);
    (card, face, index)
}

/// The replacement of `player`'s next draw that applies now, if any, by a permanent or by an
/// effect of a resolved spell or ability ([`State::next_draws`]), which this uses up unless it
/// replaces each draw. It
/// replaces a draw from an empty library too ([CR 614.11]): "Some effects replace card draws.
/// These effects are applied even if no cards could be drawn because there are no cards in the
/// affected player's library."
///
/// A replacement that has applied to this draw, or to a draw it replaced, is not offered again
/// ([`Sink::applied`], CR 614.5). Of those left, where two would do different things, the
/// drawing player chooses which applies first ([CR 616.1]): "the affected object's controller
/// (or its owner if it has no controller) or the affected player chooses one to apply". The
/// others may then apply to whatever replaced the draw (CR 616.1f). With every candidate the
/// same, the first in the order of the battlefield applies.
///
/// An optional one ([`Rewrite::MayInstead`]) that the player chooses is then offered to them.
/// If they decline it, it has had its one opportunity (CR 614.5): it is recorded as applied,
/// which `declined` counts, and the rest are collected again. The caller takes those records
/// back off [`Sink::applied`] once what replaced the draw is done; with no replacement left,
/// this does so itself.
///
/// [`Full`] if a layer refresh or a scratch list runs out of room, or where a choice stops
/// the run ([`answer`]).
///
/// [CR 614.11]: https://yawgatog.com/resources/magic-rules/#R61411
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
pub(crate) fn draw<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cycled: Option<CycledDraw<L>>,
    declined: &mut u8,
) -> Result<Option<DrawnInstead<L>>, Full> {
    let chosen = loop {
        match next_replacement(game, player, cycled) {
            Ok(Some(DrawnInstead::Static(r))) if r.is_optional() => {
                match r.accepted(game, player) {
                    Ok(true) => break Ok(Some(DrawnInstead::Static(r))),
                    Ok(false) => {
                        if let Err(full) = game.sink.applied.push(r.applied()) {
                            break Err(full);
                        }
                        *declined += 1;
                    }
                    Err(full) => break Err(full),
                }
            }
            other => break other,
        }
    };
    if !matches!(chosen, Ok(Some(_))) {
        for _ in 0..std::mem::take(declined) {
            game.sink.applied.pop();
        }
    }
    match &chosen {
        Ok(Some(DrawnInstead::Static(r))) => crate::coverage::hit(r.ability),
        // One that replaces each draw stays until its duration ends, and what it does instead
        // runs with it recorded as applied.
        Ok(Some(DrawnInstead::Next(r))) if r.instead.each_draw => {}
        Ok(Some(DrawnInstead::Next(r))) => game.state.use_up_next_draw(player, r),
        Ok(None) | Err(_) => {}
    }
    chosen
}

/// Whether the card `player` draws now comes from the bottom of their library
/// ([`Rewrite::DrawFromBottom`]). It is asked of each card as it is drawn, after every replacement
/// of the draw: an earlier card of the same instruction may have changed which permanents there
/// are or what they do. It changes only which card is taken by a draw, which is otherwise the one of
/// see [CR 121.1]: "A player draws a card by putting the top card of their library into their hand."
/// Out of line: only a game with such a card asks.
///
/// [CR 121.1]: https://yawgatog.com/resources/magic-rules/#R1211
#[cold]
#[inline(never)]
pub(crate) fn takes_from_bottom<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
) -> Result<bool, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let (s, t) = (&*game.state, game.table);
    let from_bottom = |slot, _: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Draw(players, _),
            rewrite: Rewrite::DrawFromBottom,
        } if s.is_for(&players, player, s.controller(slot)) => Some(()),
        _ => None,
    };
    let first = super::replacements(s, t, ReplacementKind::DrawFromBottom, from_bottom).next();
    if let Some((_, _, ability, ())) = first {
        crate::coverage::hit(ability);
    }
    Ok(first.is_some())
}

/// The replacement that applies to `player`'s draw now ([`draw`]), after their choice of which
/// applies first (CR 616.1). It does not use it up.
fn next_replacement<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cycled: Option<CycledDraw<L>>,
) -> Result<Option<DrawnInstead<L>>, Full> {
    // The draw may follow an instruction that changed a layer input during resolution.
    layers::refresh(game.state, game.table, game.sink)?;
    let (s, t) = (&*game.state, game.table);
    let mut found: Fixed<Option<DrawnInstead<L>>, MOST> = Fixed::new();
    let draws = |slot, ability: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Draw(players, draws),
            ..
        } if replacement::replaces_draws(ability)
            && s.is_for(&players, player, s.controller(slot))
            && replaces_this_draw(s, t, slot, player, draws, cycled) =>
        {
            Some(())
        }
        _ => None,
    };
    for (slot, index, ability, ()) in super::replacements(s, t, ReplacementKind::Draw, draws) {
        let permanent = s.permanent_at(slot).expect("a slot of the battlefield");
        if !game
            .sink
            .applied
            .as_slice()
            .contains(&(permanent.into(), index))
        {
            found.push(Some(DrawnInstead::Static(DrawReplacement {
                permanent,
                index,
                ability,
                controller: s.controller(slot),
            })))?;
        }
    }
    for next in s.next_draws(player) {
        // See CR 614.5: one that replaced this draw, or a draw this one replaced, is spent for it.
        if !game.sink.applied_draws.contains(&next.timestamp) {
            found.push(Some(DrawnInstead::Next(next)))?;
        }
    }
    let Some(&Some(first)) = found.as_slice().first() else {
        return Ok(None);
    };
    let chosen = if found.iter().flatten().all(|r| r.same_as(&first)) {
        first
    } else {
        choose_draw_replacement(game, player, &found)?
    };
    Ok(Some(chosen))
}

/// A replacement and the object it comes from ([`DrawnInstead::shown`]).
type WithSource<L> = (DrawnInstead<L>, Option<<L as Layout>::Slot>);

/// The drawing player's choice among the replacements of their draw in `found`, which do not
/// all do the same ([`draw`]): one candidate for each that differs from those before it.
///
/// Each is offered as the object it comes from ([`DrawnInstead::shown`]). Where several come from
/// one object, as two activations of one permanent with different targets do, each is offered as
/// its target instead ([`DrawnInstead::aimed`]), and the decision is about that object. One whose
/// target has left is offered as the object, and a second such one is not offered, since neither
/// has anything left to do. An effect with no target whose card is in no public zone has nothing
/// to be shown as, so it is taken only when no other applies.
#[cold]
fn choose_draw_replacement<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    found: &Fixed<Option<DrawnInstead<L>>, MOST>,
) -> Result<DrawnInstead<L>, Full> {
    let s = &*game.state;
    let mut distinct: Fixed<Option<WithSource<L>>, MOST> = Fixed::new();
    for r in found.iter().flatten() {
        if !distinct.iter().flatten().any(|(f, _)| f.same_as(r)) {
            distinct.push(Some((*r, r.shown(s, game.table)?)))?;
        }
    }
    let mut candidates = <L::Queue<Opt<L>, OPTIONS>>::default();
    let mut firsts: Fixed<Option<DrawnInstead<L>>, MOST> = Fixed::new();
    let mut about = Bitboard::EMPTY;
    for &(r, shown) in distinct.iter().flatten() {
        let alike = (distinct.iter().flatten()).filter(|(_, other)| *other == shown);
        let source = shown.map(Opt::Object);
        let options = if alike.count() > 1 {
            [r.aimed(s), source]
        } else {
            [source, r.aimed(s)]
        };
        let free = |option: &Opt<L>| !candidates.as_slice().contains(option);
        if let Some(option) = options.into_iter().flatten().find(free) {
            let aims = matches!(r, DrawnInstead::Next(next) if next.instead.target().is_some());
            if aims
                && Some(option) != source
                && let Some(slot) = shown
            {
                about |= Bitboard::single(slot);
            }
            firsts.push(Some(r))?;
            candidates.push(option)?;
        }
    }
    let Some(&Some(first)) = firsts.as_slice().first() else {
        return Ok(found.as_slice()[0].expect("a replacement that applies"));
    };
    let d = Decision::options(
        player,
        DecisionKind::ChooseObject,
        candidates,
        Prompt::new(Purpose::Replace),
    )
    .about(about);
    let chosen = answer(game.state, game.sink, &d)?
        .as_index()
        .and_then(|i| firsts.as_slice().get(i).copied().flatten());
    Ok(chosen.unwrap_or(first))
}

/// Whether a replacement of `player`'s draws that replaces those `draws` replaces the one they
/// would make now. Their `n`th card this turn is the one after the `n - 1` they have drawn.
/// Every draw but the first one they draw in their own draw step
/// (see [CR 504.1]): "First, the active player draws a card." That is the count of cards they
/// have drawn in this draw step, which counts only cards drawn: a draw that was
/// replaced never happened ([CR 614.6]), so the next one is still the first.
///
/// [CR 504.1]: https://yawgatog.com/resources/magic-rules/#R5041
/// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
fn replaces_this_draw<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Seat,
    draws: Draws,
    cycled: Option<CycledDraw<L>>,
) -> bool {
    let never_would_draw = |count| {
        vellum_kernel::Number::is_zero(s.counted(t, count, vellum_card::Span::ThisTurn, player))
    };
    match draws {
        Draws::Each => true,
        Draws::ExceptFirstInDrawStep => !is_first_of_draw_step(s, t, player),
        Draws::FirstInDrawStep => is_first_of_draw_step(s, t, player),
        // A draw that has been replaced would have happened, so the count holds it.
        Draws::FirstExceptDrawStepFirst => {
            !is_first_of_draw_step(s, t, player) && never_would_draw(Count::WouldDraw)
        }
        Draws::FirstEachTurn => {
            never_would_draw(Count::WouldDraw) && never_would_draw(Count::WouldDrawInStep)
        }
        Draws::Nth(n) | Draws::FirstTo(n) => {
            let next = vellum_kernel::Number::to_i64(s.counted(
                t,
                Count::CardsDrawn,
                vellum_card::Span::ThisTurn,
                player,
            )) + 1;
            next == i64::from(n) || (matches!(draws, Draws::FirstTo(_)) && next < i64::from(n))
        }
        // See CR 702.29a: cycling is an activated ability whose resolution instructs the player
        // to draw a card. "Another nonland card" excludes this permanent (see CR 400.7) and any
        // land card.
        Draws::FromCyclingOtherNonland => {
            cycled.is_some_and(|card| card.original != s.object_ref(slot) && !card.is_land)
        }
    }
}

/// Whether the card `player` would draw now is the first one they draw in this draw step of theirs
/// (see CR 504.1).
fn is_first_of_draw_step<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    let turn = s.turn();
    turn.step() == TurnStep::Draw
        && s.is_active(player)
        && vellum_kernel::Number::is_zero(s.counted(
            t,
            Count::DrewInDrawStep,
            vellum_card::Span::ThisTurn,
            player,
        ))
}

/// Whether every draw replacement that could apply to `player` (from a permanent, a resolved
/// spell or ability, or dredge) only instructs `player` to draw cards, so repeating draws from an
/// empty library after `player` has already attempted to draw from it cannot change the game.
#[cold]
#[inline(never)]
pub(crate) fn only_draws_for_empty<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    dredge: bool,
) -> bool {
    if dredge && !dredges(s, t, player).is_empty() {
        return false;
    }
    if s.has_next_draws() && s.next_draws(player).next().is_some() {
        return false;
    }
    let applies = |slot, ability: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Draw(players, _),
            ..
        } if replacement::replaces_draws(ability)
            && s.is_for(&players, player, s.controller(slot)) =>
        {
            Some(())
        }
        _ => None,
    };
    super::replacements(s, t, ReplacementKind::Draw, applies).all(|(slot, _, ability, ())| {
        let Behavior::Data(effect) = ability.body() else {
            return false;
        };
        effect_only_draws_for(s.controller(slot), player, effect)
    })
}

fn effect_only_draws_for(controller: Seat, player: Seat, effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Draw { player: who, .. }
            if matches!(who, Players::ThatPlayer)
                || (matches!(who, Players::You) && controller == player)
    )
}

/// Which count holds the draw that `player` would make now, in a game with a card that replaces
/// only the first of each turn ([`Draws::FirstEachTurn`], [`Draws::FirstExceptDrawStepFirst`]):
/// [`Count::WouldDrawInStep`] the first of their draw step, and [`Count::WouldDraw`] every other. It
/// is counted once it has happened, or once what replaced it has, so another replacement of that first
/// draw still applies to the draws that take its place (see [CR 616.1f]): "Once the chosen effect has
/// been applied, this process is repeated (taking into account only replacement or prevention effects
/// that would now be applicable) until there are no more left to apply."
///
/// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
#[cold]
#[inline(never)]
pub(crate) fn would_draw_count<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Count {
    if is_first_of_draw_step(s, t, player) {
        Count::WouldDrawInStep
    } else {
        Count::WouldDraw
    }
}

/// N of the dredge of the graveyard card in `slot`, if it has dredge, and the ability that says
/// it: its own, or the static ability of a permanent that gives it dredge
/// ([`State::dredge_from`]).
fn dredge_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<(&'static crate::card::Ability, u8)> {
    s.abilities(t, slot)
        .find_map(|(_, a)| match a.replacement() {
            Some(&Replacement {
                rewrite: Rewrite::Dredge(n),
                ..
            }) => Some((a, n)),
            _ => None,
        })
        .or_else(|| {
            // One test in a game where no effect reaches cards off the battlefield.
            s.reaches_elsewhere()
                .then(|| granted_dredge(s, t, slot))
                .flatten()
        })
}

/// N of the dredge an effect gives the graveyard card in `slot`, if one does, and the static
/// ability that gives it. Out of line: only a game with a card that grants dredge has one.
#[cold]
#[inline(never)]
fn granted_dredge<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<(&'static crate::card::Ability, u8)> {
    let card = s.card_in(s.object_ref(slot), vellum_kernel::reference::Graveyard)?;
    let (reach, n) = s.dredge_from(t, card)?;
    Some((s.reach_ability(t, reach), n))
}

/// The cards in `player`'s graveyard whose dredge could replace their next draw
/// ([CR 702.52a]): "As long as you have at least N cards in your library, if you would draw a
/// card, you may instead mill N cards and return this card from your graveyard to your hand."
/// Dredge works only there, and only for the card's owner, whose graveyard it is.
///
/// [CR 702.52a]: https://yawgatog.com/resources/magic-rules/#R70252a
pub fn dredges<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    let library = s.library_cards_from_top(player).count();
    s.only_cards(s.zone(ZoneKey::Of(player, Zone::Graveyard)))
        .filter(|slot| dredge_of(s, t, slot).is_some_and(|(_, n)| library >= usize::from(n)))
}

/// Offers `player` the dredge abilities that could replace their next draw, if any
/// ([`dredges`]), and carries out the one they choose: they mill N cards, then return the
/// card from their graveyard to their hand ([CR 702.52a]). Returns whether the draw was
/// replaced. One draw is replaced by at most one dredge (CR 616.1f: once one has applied there
/// is no draw left to replace).
///
/// The choice is among the dredge cards and the draw itself ([`Purpose::Replace`]). Declining
/// every dredge leaves the replacements of draws by permanents to apply ([`draw`]).
///
/// [CR 702.52a]: https://yawgatog.com/resources/magic-rules/#R70252a
pub(crate) fn dredge<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<bool, Full> {
    let cards = dredges(game.state, game.table, player);
    if cards.is_empty() {
        return Ok(false);
    }
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Done)?;
    Candidates::<L>::extend_options(&mut options, cards, |out, slot| out.push(Opt::Object(slot)))?;
    let d = Decision::options(
        player,
        DecisionKind::ChooseUpTo,
        options,
        Prompt::new(Purpose::Replace),
    );
    let Some(Opt::Object(card)) = d.candidates.option(answer(game.state, game.sink, &d)?) else {
        return Ok(false);
    };
    let (ability, n) = dredge_of(game.state, game.table, card).expect("a dredge card");
    crate::coverage::hit(ability);
    let s = &*game.state;
    game.sink.enter_source(|| s.object_ref(card));
    let done = actions::mill::mill(game, player, L::Count::from(n)).and_then(|_| {
        let card = Bitboard::single(card);
        zones::move_all_by(game, player, card, Zone::Hand, Reason::Effect)
    });
    game.sink.leave();
    done.map(|()| true)
}
