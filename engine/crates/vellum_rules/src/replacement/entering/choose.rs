//! A player a permanent chooses as it enters ([`vellum_card::Rewrite::Choose`] of
//! [`ChosenKind::Player`] or [`ChosenKind::Opponent`]), as Stuffy Doll's "As this creature
//! enters, choose a player." and Nyxathid's "choose an opponent." The choice is one pick among
//! the players offered ([`catalog::player_decision`]), made before the permanent enters (see
//! CR 614.12a). In a two-player game an opponent is the one player offered, so nobody is asked.
//! Looking at an opponent's hand as the permanent enters ([`vellum_card::Rewrite::LookAtHand`])
//! chooses the opponent the same way.
//! An anchor word of the entering face ([`ChosenKind::Anchor`]) is one option of a mode.
//!
//! Implements: none. Asks the choice the parent module's rule makes.

use vellum_card::{ChosenKind, Face, Prompt, Purpose};
use vellum_kernel::chosen::ChosenValue;

use super::super::answer;
use crate::bitboard::Bitboard;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::state::{State, Zone, ZoneKey};
use crate::table::GameTable;

/// The player of `kind` that `chooser` chooses for the permanent in `slot` as it enters or
/// transforms,
/// asked through the record of answers, or `None` where no player can be chosen.
///
/// Out of line: only a game with a card that chooses a player comes here.
#[cold]
#[inline(never)]
pub(crate) fn player<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    chooser: Seat,
    kind: ChosenKind,
) -> Result<Option<ChosenValue<L>>, Full> {
    let Some(d) = catalog::player_decision(s, chooser, kind, Bitboard::single(slot))? else {
        return Ok(None);
    };
    let chosen = d.candidates.option(answer(s, sink, &d)?);
    Ok(Some(catalog::player_value(chosen)))
}

/// The anchor word of `face`, the face the permanent in `slot` enters with, that `player`
/// chooses for it ([`Purpose::Anchor`]): Hollowmurk Siege's "choose Sultai or Abzan". A copy
/// chooses among the words of the face it copies.
#[cold]
#[inline(never)]
pub(super) fn anchor<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    face: &Face,
) -> Result<ChosenValue<L>, Full> {
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for n in t.anchors_of(face) {
        options.push(Opt::Number(L::Count::from(n)))?;
    }
    let prompt = Prompt::new(Purpose::Anchor);
    let d = Decision::options(player, DecisionKind::Mode, options, prompt)
        .about(Bitboard::single(slot));
    let chosen = d.candidates.option(answer(s, sink, &d)?);
    Ok(catalog::value(ChosenKind::Anchor, chosen))
}

/// Has `player`, who will control the permanent in `slot`, look at the hand of an opponent they
/// choose as it enters ([`vellum_card::Rewrite::LookAtHand`]). The look is made in the run that
/// enters the permanent, so a choice that follows in the same run is asked with the hand known.
/// A player with no opponent looks
/// at nothing.
#[cold]
#[inline(never)]
pub(super) fn look_at_hand<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
) -> Result<(), Full> {
    let chosen = self::player(s, sink, slot, player, ChosenKind::Opponent)?;
    if let Some(ChosenValue::Player(opponent)) = chosen {
        let hand = s.zone(ZoneKey::Of(opponent, Zone::Hand));
        s.look_and_record(sink, player, hand);
    }
    Ok(())
}
