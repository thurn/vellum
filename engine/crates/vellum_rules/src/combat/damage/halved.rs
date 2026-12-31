//! "Deals damage to that player equal to half the damage dealt by one of those sorcery spells this
//! turn, rounded down" ([`vellum_card::ChoiceEffect::DealHalfOfSpellsDamage`]).
//!
//! Implements: none. The damage module declares the rules of dealing damage.

use vellum_card::prompt::Purpose;
use vellum_card::{ChosenKind, Filter, Players, Prompt};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::to_players;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::{DecisionKind, Opt};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use vellum_kernel::chosen::ChosenValue;

/// Has the ability's controller choose a player who cast one of `spells` this turn and then one of
/// those that player cast, both as it resolves (see [CR 608.2d]): "If an effect of a spell or ability
/// offers any choices other than choices already made as part of casting the spell, activating the
/// ability, or otherwise putting the spell or ability on the stack, the player announces these while
/// applying the effect." The resolving source then deals that player half the damage that spell has
/// dealt this turn, rounded down.
///
/// Each spell is offered by its place among all those cast this turn ([`Opt::Number`]), since the card
/// may be somewhere no player sees it now, or have been cast twice. The one that dealt the most comes
/// first. With no player to choose, nothing happens, and spells that would all deal the same are no
/// choice.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spells: &'static Filter,
) -> Result<Outcome<L>, Stop> {
    let Some(you) = run.chooser(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let table = run.game().table;
    let s = run.state();
    let cast = s.spells_cast_as(table, spells);
    let living = s.players();
    let casters =
        (cast.iter().map(|&(caster, ..)| caster)).filter(|&caster| living.contains(caster));
    let casters = (ChosenKind::Player, PlayerSet::of(casters));
    let (game, resolution) = run.resolving();
    let chosen = choices::player(game, resolution, you, casters, Bitboard::EMPTY)?;
    let Some(ChosenValue::Player(player)) = chosen else {
        return Ok(Outcome::NOTHING);
    };
    let s = run.state();
    let mut offered: Vec<(usize, u64)> = (cast.iter().enumerate())
        .filter(|(_, (caster, ..))| *caster == player)
        .map(|(place, &(_, spell, _))| (place, s.damage_dealt_by(spell).to_u64()))
        .collect();
    offered.sort_by_key(|&(_, dealt)| std::cmp::Reverse(dealt));
    let Some(&(_, most)) = offered.first() else {
        return Ok(Outcome::NOTHING);
    };
    let dealt = if offered.iter().all(|&(_, dealt)| dealt / 2 == most / 2) {
        most
    } else {
        let options = (offered.iter())
            .map(|&(place, _)| L::Count::try_from_usize(place).map(Opt::Number))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(Full::here)?;
        let prompt = Prompt::new(Purpose::OneOf);
        let (game, resolution) = run.resolving();
        let kind = DecisionKind::Mode;
        let none = Bitboard::EMPTY;
        let chosen = choices::option(game, resolution, you, kind, options, prompt, none)?;
        let place = |&&(place, _): &&(usize, u64)| matches!(chosen, Opt::Number(n) if n.to_usize() == place);
        offered.iter().find(place).map_or(0, |&(_, dealt)| dealt)
    };
    let half = L::Count::try_from_u64(dealt / 2).ok_or_else(Full::here)?;
    Ok(to_players(run, PlayerSet::only(player), half)?)
}
