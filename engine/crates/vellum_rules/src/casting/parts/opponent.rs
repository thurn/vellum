//! Paying a cost by having an opponent gain life, as Roar of Jukai's splice cost "An opponent
//! gains 5 life" does: where more than one opponent can gain life, the player paying chooses
//! which as they pay (see
//! [CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h)): "The player pays the
//! total cost." It is asked in the step that pays a part one choice at a time
//! ([`CastStep::Objects`]). "Have each other player gain 5 life" leaves nothing to choose
//! ([`give_each`]).
//!
//! Implements: none. Pays a part as the enclosing module does (CR 601.2h).

use vellum_card::{Prompt, Purpose};

use super::{
    CastStep, Casting, CostPart, Decision, DecisionKind, Full, GameTable, Layout, OPTIONS, Opt,
    Paid, PayingObjects, Pending, Queue as _, Sink, StackEntry, State, escalate, part_paid, pay,
    splice, step, top,
};
use crate::continuous::rule_change::cant_gain_life;
use crate::game::{Game, life};
use crate::ids::Seat;

/// The life the opponent chosen gains, if the casting `c` is asking which opponent that is.
pub(super) fn gains<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Option<u8> {
    let CastStep::Objects(paying) = c.step else {
        return None;
    };
    match part_paid(s, t, entry, c, paying.part) {
        Some(Paid::Part(CostPart::OpponentGainsLife(n))) => Some(*n),
        _ => None,
    }
}

/// Whether `player` can pay `part`, which has other players gain life: some opponent can gain it, or
/// each other player can (see [CR 119.7]): "If an effect says that a player can't gain life, ... a cost
/// that involves having that player gain life can't be paid". With no other player left there is
/// nobody to give it.
///
/// [CR 119.7]: https://yawgatog.com/resources/magic-rules/#R1197
pub(crate) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    part: &CostPart,
) -> bool {
    if matches!(part, CostPart::EachOtherPlayerGainsLife(_)) {
        s.players()
            .without(player)
            .in_seat_order()
            .all(|other| !cant_gain_life(s, t, other))
    } else {
        splice::gainers(s, t, player).next().is_some()
    }
}

/// Has each player but `player` gain `n` life, in turn order, each of them apart.
#[cold]
#[inline(never)]
pub(super) fn give_each<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    n: u8,
) -> Result<(), Full> {
    for other in s.players_in_turn_order(s.players().without(player)) {
        give(s, t, sink, other, n)?;
    }
    Ok(())
}

/// Has `opponent` gain `n` life.
fn give<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    opponent: Seat,
    n: u8,
) -> Result<(), Full> {
    life::gain(&mut Game::new(s, t, sink), opponent, L::Life::from(n))
}

/// Pays the part at `index`, which has an opponent gain `n` life: asks which where more than
/// one can, and returns whether it asked.
pub(super) fn pay_or_ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    index: u8,
    n: u8,
) -> Result<bool, Full> {
    let mut gainers = splice::gainers(s, t, c.player);
    let (first, second) = (gainers.next(), gainers.next());
    drop(gainers);
    if second.is_some() {
        c.step = CastStep::Objects(PayingObjects::start(index, 1));
        s.ask(Pending::Casting(c));
        return Ok(true);
    }
    // The casting was offered only while some opponent could gain life (see CR 119.7).
    if let Some(opponent) = first {
        give(s, t, sink, opponent, n)?;
    }
    Ok(false)
}

/// The question of which opponent gains the life.
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for opponent in splice::gainers(s, t, c.player) {
        list.push(Opt::Player(opponent))?;
    }
    Ok(Decision::options(
        c.player,
        DecisionKind::ChooseObject,
        list,
        Prompt::new(Purpose::ChoosePlayer),
    ))
}

/// Has the opponent chosen gain `n` life, and pays the parts after this one.
#[cold]
#[inline(never)]
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
    option: Option<Opt<L>>,
    n: u8,
) -> Result<(), Full> {
    let Some(Opt::Player(opponent)) = option else {
        unreachable!("an opponent to gain the life");
    };
    let index = step(&c).part;
    give(s, t, sink, opponent, n)?;
    debug_assert_eq!(top(s).controller(), c.player);
    pay(s, t, sink, c, escalate::after(index))
}
