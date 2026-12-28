//! "The sector of your choice" (see [CR 702.158d]): "choose one of the three sector designations,
//! then perform that action on each creature with that sector designation."
//!
//! [CR 702.158d]: https://yawgatog.com/resources/magic-rules/#R702158d

use vellum_card::{Prompt, Purpose, Sector, Types};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// [`KeywordEffect::ChooseSector`](vellum_card::KeywordEffect::ChooseSector): the controller
/// chooses alpha, beta or gamma as the instruction is reached (see [CR 608.2d]): "the player
/// announces these while applying the effect." A sector with no creatures may be chosen. The
/// outcome is each creature in the sector, whoever controls it.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let player = run.you();
    let (game, resolution) = run.resolving();
    let numbers = Sector::ALL.map(|sector| sector as u8);
    let prompt = Prompt::new(Purpose::Sector);
    let chosen = choices::number_among(game, resolution, player, numbers, prompt)?;
    let sector = Sector::from_index(chosen).expect("one of the three sectors");
    let s = run.state();
    let creatures: Bitboard<L::Slot> = (s.permanents_with_derived())
        .filter(|&(slot, d)| d.types.contains(Types::CREATURE) && s.sector_of(slot) == Some(sector))
        .map(|(slot, _)| slot)
        .collect();
    Ok(Outcome::acted_on(s, creatures))
}
