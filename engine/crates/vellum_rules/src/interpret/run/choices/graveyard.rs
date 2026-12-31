//! "Each opponent chooses two cards in their graveyard and exiles the rest"
//! ([`vellum_card::ChoiceEffect::KeepInGraveyardExileRest`]).
//!
//! Implements: none. The rules on these choices and on exile belong to other modules.

use vellum_card::{Filter, Part, Place, Players, Prompt, Purpose, ZoneSet};

use crate::actions::exile::exile;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

/// Pick at most one matching card from the union of `zones` for `player` and put it onto the
/// battlefield tapped (see CR 608.2d). When a hand is among `zones`, unselected cards stay
/// hidden: the prompt records no hand cards in its `about` set, and `pick_shown` records the
/// taken slot rather than a candidate index so determinized views agree.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn put_tapped_from_either<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    filter: Filter,
    zones: ZoneSet,
) -> Result<Outcome<L>, Stop> {
    let mut moved = Bitboard::EMPTY;
    let prompt = Prompt::new(Purpose::Choose)
        .most(1)
        .places(Place::Battlefield, Place::None);
    for who in run.in_turn_order(player) {
        let mut pool = Bitboard::EMPTY;
        let mut public_about = Bitboard::EMPTY;
        let mut hidden_possible = false;
        for zone in [Zone::Hand, Zone::Graveyard] {
            if zones.contains(zone) {
                let cards = run
                    .state()
                    .only_cards(run.state().zone(ZoneKey::Of(who, zone)));
                let matching = run.scene().passing(cards, filter);
                pool |= matching;
                if zone == Zone::Hand {
                    // Hand size is public; its contents are not, so never short-circuit on
                    // whether a hidden card matches the filter.
                    hidden_possible = !cards.is_empty();
                } else {
                    public_about |= matching;
                }
            }
        }
        if public_about.is_empty() && !hidden_possible {
            continue;
        }
        let (game, resolution) = run.resolving();
        let agreed = resolution.described_by(filter, |resolution| {
            choices::yes_no(
                game,
                resolution,
                who,
                prompt.part(Part::Whether),
                public_about,
            )
        })?;
        if !agreed || pool.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let picked = resolution.described_by(filter, |resolution| {
            choices::pick_shown(game, resolution, who, pool, prompt.part(Part::Pick))
        })?;
        let going = Bitboard::single(picked);
        run.remember(going)?;
        crate::zones::put_onto_battlefield_tapped(run.game(), who, going)?;
        moved |= going;
    }
    Ok(Outcome::acted_on(run.state(), moved))
}

/// Each of `players` in turn order chooses `keep` cards of their own graveyard (see CR 101.4),
/// and then all the other cards of those graveyards are exiled at once. A player with no more
/// than `keep` cards is asked nothing. The outcome is the cards exiled.
pub(super) fn keep_and_exile_rest<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    keep: u8,
) -> Result<Outcome<L>, Stop> {
    let mut rest = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let graveyard = run.state().zone(ZoneKey::Of(player, Zone::Graveyard));
        let mut left = run.state().only_cards(graveyard);
        if run.state().unstacked(left).count() <= u32::from(keep) {
            continue;
        }
        for _ in 0..keep {
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::Choose);
            let kept = choices::pick(game, resolution, player, left, prompt)?;
            left.remove(kept);
        }
        rest |= left;
    }
    if rest.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(rest)?;
    let taker = run.taker();
    exile(run.game(), taker, rest)?;
    Ok(run.now_exiled(rest)?)
}
