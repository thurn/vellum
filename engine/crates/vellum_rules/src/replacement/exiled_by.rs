//! A permanent exiled instead of dying by an ability that then does something more
//! ([`Rewrite::ExileLinked`]): "If a nontoken creature an opponent controls would die, instead
//! exile it and you gain 2 life."
//!
//! A permanent that exiles cards instead of them being put into a graveyard, and has an ability
//! about the cards "exiled with" it, only links them ([`ReplacementKind::ExileLink`]).
//!
//! Implements: none. Finishes the moves its parent module replaces.
//!
//! [`Rewrite::ExileLinked`]: vellum_card::Rewrite::ExileLinked
//! [`ReplacementKind::ExileLink`]: vellum_kernel::event::ReplacementKind::ExileLink

use vellum_card::ObjectAbility;
use vellum_kernel::event::ExiledBy;
use vellum_kernel::memos::LinkKind;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::resolution::Resolution;
use crate::state::{AbilityRef, PendingTrigger, State, TriggerInfo, TriggeredAbility, Zone};
use crate::table::GameTable;

/// Notes that `ability` of `permanent` exiles the permanent in `exiled`, before anything of the
/// batch moves: `permanent` may leave with it (The Darkness Crystal's ruling: "those creature
/// cards will be exiled and you'll gain 2 life for each of them").
#[cold]
#[inline(never)]
pub(super) fn note<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    exiled: L::Slot,
    permanent: L::Slot,
    ability: ObjectAbility,
) {
    let (card, face, ability) = super::ability_card(s, t, permanent, ability);
    sink.exiled_by.push(ExiledBy {
        exiled,
        source: s.object_ref(permanent),
        card,
        face,
        ability,
        controller: s.controller(permanent),
    });
}

/// Once the batch has moved, links each card exiled this way to the permanent whose ability
/// exiled it, if that is still there, and does the rest of the ability, in the order the cards
/// moved.
#[cold]
#[inline(never)]
pub(super) fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    // What the rest does may move something else, which starts with none of these.
    for by in std::mem::take(&mut sink.exiled_by) {
        if s.object(by.exiled).zone() != Zone::Exile {
            continue;
        }
        let mut game = Game::new(&mut *s, t, &mut *sink);
        let exiled: Bitboard<L::Slot> = std::iter::once(by.exiled).collect();
        crate::objects::linked::link(&mut game, exiled, by.source, LinkKind::ExiledWith)?;
        let of = AbilityRef {
            source: Some(by.source),
            card: by.card,
            face: by.face,
            ability: TriggeredAbility::own(by.ability),
            controller: by.controller.into(),
        };
        carry_out(&mut game, of, TriggerInfo::default())?;
    }
    Ok(())
}

/// Does the body of the replacement ability `of`, an instruction that asks nothing, for what `info`
/// names.
#[allow(
    clippy::disallowed_methods,
    reason = "the ability is one printed on the face it was read from, whose permanent may have left"
)]
pub(super) fn carry_out<L: Layout>(
    game: &mut Game<'_, L>,
    of: AbilityRef<L, TriggeredAbility>,
    info: TriggerInfo<L>,
) -> Result<(), Full> {
    let ability = of.ability.of_face(game.table.def(of.card).face(of.face));
    let of = PendingTrigger {
        of,
        info,
        words: None,
        batch: Default::default(),
    };
    let mut resolution = Resolution::of_trigger(&of, ability);
    game.sink
        .enter_source(|| of.of.source.expect("a permanent has the ability"));
    let flow = interpret::resolve_own(game, &mut resolution);
    game.sink.leave();
    match flow {
        // Only a finished game stops an instruction that asks nothing.
        Ok(()) | Err(Stop::Pause) => Ok(()),
        Err(Stop::Full(full)) => Err(full),
        Err(Stop::EndTurn | Stop::RestartGame) => {
            unreachable!("the card table refuses such an instruction after a replacement")
        }
    }
}
