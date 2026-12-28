//! Throwing a card onto the battlefield.
//!
//! Implements: none. The card's instructions specify the flip and its consequences.

use vellum_card::prelude::permanents;
use vellum_card::prompt::{Prompt, Purpose};
use vellum_card::throw::Mat;
use vellum_card::{ChosenKind, Objects, Players, Throw, Types};
use vellum_kernel::chosen::ChosenValue;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::chance;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The cells of a throw prompt in mat order. Battlefield order breaks ties.
pub fn mat<L: Layout>(s: &State<L>, t: &GameTable, candidates: Bitboard<L::Slot>) -> Vec<L::Slot> {
    let mut cells: Vec<_> = s
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| candidates.contains(slot))
        .collect();
    vellum_kernel::sorting::by_key(&mut cells, |&slot| {
        let types = s.types(t, slot);
        if types.contains(Types::CREATURE) {
            0
        } else if types.contains(Types::LAND) {
            2
        } else {
            1
        }
    });
    cells
}

/// See [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d):
/// "the player announces these while applying the effect." The controller
/// chooses whose permanents to throw onto and where to aim on that mat.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    throw: &'static Throw,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.chooser(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let eligible =
        run.permanents(permanents(throw.onto)).slots() & !run.scene().objects(Objects::This);
    if eligible.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let (game, resolution) = run.resolving();
    let Some(ChosenValue::Player(owner)) = choices::player(
        game,
        resolution,
        player,
        (ChosenKind::Player, game.state.players()),
        eligible,
    )?
    else {
        return Ok(Outcome::NOTHING);
    };
    let candidates = eligible.filter(|slot| game.state.controller(slot) == owner);
    if candidates.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let cells = mat(game.state, game.table, candidates);
    let layout = Mat::new(u16::try_from(cells.len()).map_err(|_| Full::here())?);
    let prompt = Prompt::new(Purpose::Throw);
    let picked = choices::pick(game, resolution, player, candidates, prompt)?;
    let cell = cells
        .iter()
        .position(|&slot| slot == picked)
        .expect("a mat candidate");
    let aim = choices::throw_aim(game, resolution, player, candidates)?;
    let Some(touched) = chance::landing(
        game.state,
        game.sink,
        player,
        &layout,
        &cells,
        u16::try_from(cell).expect("cell on a mat"),
        aim,
    )?
    else {
        return Ok(Outcome::NOTHING);
    };
    run.carry_out_sequence_after(Outcome::acted_on(run.state(), touched), throw.hit)
}
