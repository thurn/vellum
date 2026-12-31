//! What a permanent's own ability does as it transforms ([`Replaced::ThisTransforms`]): "As this
//! creature transforms into [name], [do something]."
//!
//! Implements: CR 701.27i
//!
//! Turning by day or night ([`attach_turned`]) happens outside any resolution, so only an Aura's
//! attaching to a player is done then. The card table refuses the rest with daybound.

use vellum_card::{Ability, AbilityIx, ChosenKind, ExceptIx, Objects, Prompt};
use vellum_card::{Purpose, Replaced, Rewrite};
use vellum_kernel::copiable::additions::Addition;
use vellum_kernel::reference::Permanent;

use crate::actions::attach;
use crate::card::{FaceIx, Flow, Stop};
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{self, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement;
use crate::replacement::event::Sink;
use crate::resolution::Resolution;
use crate::state::{AbilityRef, PendingTrigger, State, TriggerInfo, TriggeredAbility};
use crate::table::GameTable;

/// Has the permanent in `slot`, which has just turned over, do what its abilities say it does as
/// it transforms: "If a double-faced permanent would have an 'As [this permanent] transforms . .
/// .' ability after it transforms or converts, that ability is applied while that permanent is
/// transforming or converting, not afterward." ([CR 701.27i]) The abilities are those of the face
/// now up, so one that names the face it transforms into applies only on that transform. The
/// permanent's controller makes the choice and is "you", whoever had it transform.
///
/// Out of line: only a game with a card that says so comes here
/// ([`crate::table::Capability::ActsAsTransforms`]).
///
/// [CR 701.27i]: https://yawgatog.com/resources/magic-rules/#R70127i
#[cold]
#[inline(never)]
pub(super) fn apply<L: Layout>(run: &mut Run<'_, '_, L>, slot: L::Slot) -> Result<(), Stop> {
    let game = run.game();
    let Some(permanent) = game.state.permanent_at(slot) else {
        return Ok(());
    };
    let abilities: Vec<(vellum_card::ObjectAbility, &'static Ability, Rewrite)> =
        replacement::statics(game.state, game.table, slot, |_, r| {
            matches!(r.replaces, Replaced::ThisTransforms).then_some(r.rewrite)
        })
        .collect();
    for (index, ability, rewrite) in abilities {
        crate::coverage::hit(ability);
        let controller = run.state().controller(slot);
        let game = run.game();
        // Read before a copy effect can change whose ability this is.
        let of = replacement::ability_card(game.state, game.table, slot, index);
        if let Rewrite::Choose(kind, _) = rewrite {
            choose(run, slot, controller, kind)?;
        } else if rewrite == Rewrite::AttachToChosenPlayer {
            attach_to_player(game.state, game.table, game.sink, permanent)?;
        } else if let Rewrite::BecomeCopyOf { of: among, except } = rewrite {
            copy_one(run, permanent, controller, (of, ability), (among, except))?;
            carry_out(run, permanent, controller, (of, ability))?;
        } else {
            carry_out(run, permanent, controller, (of, ability))?;
        }
    }
    Ok(())
}

/// Attaches the permanent in `slot`, which day or night has just turned over, to the player its
/// controller chooses, if the face now up says so ([CR 701.27i]).
///
/// [CR 701.27i]: https://yawgatog.com/resources/magic-rules/#R70127i
#[cold]
#[inline(never)]
pub(crate) fn attach_turned<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    let Some(permanent) = s.permanent_at(slot) else {
        return Ok(());
    };
    let attaches = replacement::statics(s, t, slot, |_, r| {
        (matches!(r.replaces, Replaced::ThisTransforms)
            && r.rewrite == Rewrite::AttachToChosenPlayer)
            .then_some(())
    })
    .next()
    .map(|(_, ability, ())| ability);
    if let Some(ability) = attaches {
        crate::coverage::hit(ability);
        attach_to_player(s, t, sink, permanent)?;
    }
    Ok(())
}

/// Its controller chooses one of the players the Aura `permanent` can enchant, who is not
/// targeted, and it becomes attached to that player. With none to choose it stays unattached,
/// for state-based actions to see.
fn attach_to_player<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    layers::refresh(s, t, sink)?;
    let slot = permanent.slot();
    let players = s
        .players()
        .filter(|player| attach::may_enchant_player(s, t, slot, player));
    if players.is_empty() {
        return Ok(());
    }
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    for player in players.in_seat_order() {
        options.push(Opt::Player(player))?;
    }
    let decision = Decision::options(
        s.controller(slot),
        DecisionKind::ChooseObject,
        options,
        Prompt::new(Purpose::Enchant).most(1),
    )
    .about(crate::bitboard::Bitboard::single(slot));
    let answer = replacement::answer(s, sink, &decision)?;
    if let Some(Opt::Player(player)) = decision.candidates.option(answer) {
        s.attach_to_player(permanent, player);
        layers::refresh(s, t, sink)?;
    }
    Ok(())
}

/// The permanent's controller chooses one of the objects `among`, and it becomes a copy of that
/// one with the exception at `except` of its face (see [CR 707.9]): "Copy effects may include
/// modifications or exceptions to the copying process." With none to choose it copies nothing.
///
/// [CR 707.9]: https://yawgatog.com/resources/magic-rules/#R7079
fn copy_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanent: Permanent<L>,
    controller: Seat,
    (of, ability): (AbilityOf<L>, &'static Ability),
    (among, except): (Objects, ExceptIx),
) -> Result<(), Stop> {
    let slot = permanent.slot();
    let game = run.game();
    let mut resolution = own_resolution(permanent, controller, of, ability);
    let found = Run::new(game, &mut resolution).scene().objects(among);
    if found.is_empty() {
        return Ok(());
    }
    let prompt = Prompt::new(Purpose::EnterAsCopy).most(1);
    let decision = Decision::objects(controller, DecisionKind::ChooseObject, found, prompt)
        .about(crate::bitboard::Bitboard::single(slot));
    let answer = replacement::answer(game.state, game.sink, &decision)?;
    let Some(original) = decision.candidates.object(answer) else {
        return Ok(());
    };
    let (_, face, _) = of;
    let words = resolution.words(game);
    let (s, t) = (&mut *game.state, game.table);
    let values = s.copiable_to_copy(original).recorded(t).with_addition_of(
        Addition::listed(t, of.0, face, except),
        t,
        &words,
        s.copiable_to_copy(slot),
    )?;
    s.become_copy(
        t,
        of.0,
        permanent,
        values,
        crate::state::Duration::Indefinite,
    )?;
    layers::refresh(s, t, game.sink)?;
    Ok(())
}

/// The card, face and place on it of an ability ([`replacement::ability_card`]).
type AbilityOf<L> = (<L as Layout>::Card, FaceIx, AbilityIx);

/// The permanent's controller chooses a player of `kind`, whom the permanent remembers in place of
/// one it chose before. With one player to choose, nobody is asked. The question goes through the
/// run's record of answers, as one a permanent asks as it enters does, since the instruction to
/// transform asks nothing itself.
fn choose<L: Layout>(
    run: &mut Run<'_, '_, L>,
    slot: L::Slot,
    controller: Seat,
    kind: ChosenKind,
) -> Result<(), Stop> {
    let game = run.game();
    if let Some(value) = replacement::choose_player(game.state, game.sink, slot, controller, kind)?
    {
        game.state.choose_anew(slot, value)?;
    }
    Ok(())
}

/// Carries out the body of `ability`, which asks nothing (the card table refuses one that does), as
/// a resolution carries out instructions, with the permanent as its source and `controller` as
/// "you".
fn carry_out<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanent: Permanent<L>,
    controller: Seat,
    (of, ability): (AbilityOf<L>, &'static Ability),
) -> Flow {
    let source = permanent.into();
    let game = run.game();
    let mut resolution = own_resolution(permanent, controller, of, ability);
    game.sink.enter_source(|| source);
    let flow = interpret::resolve_apart(game, &mut resolution);
    game.sink.leave();
    flow
}

/// The resolution an ability of the transforming permanent runs as, with the permanent as its
/// source and `controller` as "you".
fn own_resolution<'a, L: Layout>(
    permanent: Permanent<L>,
    controller: Seat,
    (card, face, index): AbilityOf<L>,
    ability: &'static Ability,
) -> Resolution<'a, L> {
    let of = PendingTrigger {
        of: AbilityRef {
            source: Some(permanent.into()),
            card,
            face,
            ability: TriggeredAbility::own(index),
            controller: controller.into(),
        },
        info: TriggerInfo::default(),
        words: None,
        batch: Default::default(),
    };
    Resolution::of_trigger(&of, ability)
}
