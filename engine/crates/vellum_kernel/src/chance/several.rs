//! Several dice rolled by one instruction.
//!
//! Implements: none. Rolls dice for the rules module that owns CR 706.

use super::chance_roll;
use crate::event::Sink;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

/// The most faces a die rolled with others may have. The record of a body that pauses holds one
/// entry for each face, and it can mark no more than 32 random entries.
pub const MOST_FACES: u8 = 20;

/// Rolls two dice together, ignoring `ignored` low dice, and keeps the remaining pair in
/// draw order. A paused body records both retained values, so a retry keeps the same order
/// while advancing the random stream by the original number of draws.
pub fn roll_pair<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    sides: u8,
    ignored: u8,
) -> Result<[u8; 2], Full> {
    let sides = sides.clamp(1, MOST_FACES);
    let recorded = sink.asking.random_outcome().map(|first| {
        let second = sink
            .asking
            .random_outcome()
            .expect("a retained pair records two results");
        [first, second]
    });
    let mut strongest = [(0, 0u16); 2];
    for position in 0..u16::from(ignored) + 2 {
        let drawn = draw(s, sides);
        if recorded.is_none() {
            let result = chance_roll(s, sink, player, sides, drawn).clamp(1, sides);
            if result > strongest[0].0 {
                strongest[1] = strongest[0];
                strongest[0] = (result, position);
            } else if result > strongest[1].0 {
                strongest[1] = (result, position);
            }
        }
    }
    if let Some(pair) = recorded {
        return Ok(
            pair.map(|result| u8::try_from(Into::<usize>::into(result)).expect("a die face"))
        );
    }
    if strongest[0].1 > strongest[1].1 {
        strongest.swap(0, 1);
    }
    let pair = strongest.map(|(result, _)| result);
    for result in pair {
        sink.asking
            .note_random(super::index::<L>(usize::from(result)))?;
    }
    Ok(pair)
}

fn draw<L: Layout>(s: &mut State<L>, sides: u8) -> u8 {
    u8::try_from(s.rng.other.below(u64::from(sides))).expect("a draw below a u8 fits in a u8") + 1
}

/// Rolls `count` dice with `sides` faces for `player`, and `ignored` more like them, drops the
/// `ignored` lowest results, and returns how many of the rest show each face, from 1.
///
/// The record holds those counts and no single die, so that it stays as short for thousands of
/// dice as for two. A body run again after a pause draws as before, so that the random stream
/// stays where it was, and reads the counts back.
pub fn roll_several<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    sides: u8,
    count: u16,
    ignored: u8,
) -> Result<[u16; MOST_FACES as usize], Full> {
    let sides = sides.clamp(1, MOST_FACES);
    let mut faces = [0u16; MOST_FACES as usize];
    let mut recorded = false;
    for face in faces.iter_mut().take(usize::from(sides)) {
        if let Some(entry) = sink.asking.random_outcome() {
            *face = u16::try_from(Into::<usize>::into(entry)).map_err(|_| Full::here())?;
            recorded = true;
        }
    }
    for _ in 0..u32::from(count) + u32::from(ignored) {
        let drawn = draw(s, sides);
        if !recorded {
            let result = chance_roll(s, sink, player, sides, drawn).clamp(1, sides);
            faces[usize::from(result - 1)] += 1;
        }
    }
    if recorded {
        return Ok(faces);
    }
    let mut left = u16::from(ignored);
    for face in &mut faces {
        let dropped = left.min(*face);
        *face -= dropped;
        left -= dropped;
    }
    for &face in faces.iter().take(usize::from(sides)) {
        // A count too large for the layout's index widens the game.
        let entry = L::Index::try_from(usize::from(face)).map_err(|_| Full::here())?;
        sink.asking.note_random(entry)?;
    }
    Ok(faces)
}
