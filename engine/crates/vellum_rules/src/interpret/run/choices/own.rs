//! "Exile a permanent you control or a card from your hand or graveyard"
//! ([`vellum_card::ChoiceEffect::ExileOneOfOwn`]), "that player returns one of the exiled cards
//! they own to the battlefield" ([`vellum_card::ChoiceEffect::ReturnOneOf`]), and "for each opponent,
//! choose a land card that player owns exiled this way"
//! ([`vellum_card::ChoiceEffect::ChooseOwnedFrom`]).
//!
//! Implements: none. The rules on these choices and on exile belong to other modules.

use vellum_card::{Filter, Objects, Place, Players, Prompt, Purpose, Types, ZoneSet};

use crate::actions::exile::exile;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::Entry;
use crate::replacement::has_nothing_to_enchant;
use crate::state::{Zone, ZoneKey};

/// What `player` may choose now: the permanents they control, whoever owns them, and the cards of
/// their own hand and graveyard, as far as `zones` lists those zones. A token that the resolving
/// ability can't exile is not offered ([`Run::without_protected_tokens`]).
fn candidates<L: Layout>(run: &Run<'_, '_, L>, player: Seat, zones: ZoneSet) -> Bitboard<L::Slot> {
    let state = run.state();
    let mut found = Bitboard::EMPTY;
    if zones.contains(Zone::Battlefield) {
        let permanents = state.permanents().slots();
        let theirs = permanents.filter(|slot| state.controller(slot) == player);
        found |= run.without_protected_tokens(theirs);
    }
    for zone in [Zone::Hand, Zone::Graveyard] {
        if zones.contains(zone) {
            found |= state.only_cards(state.zone(ZoneKey::Of(player, zone)));
        }
    }
    found
}

/// `player` chooses one of their own objects (see CR 608.2d) and it is exiled. The ability's source
/// is offered with the rest. A player with nothing is asked nothing (see CR 609.3). The outcome is
/// what is in exile.
pub(super) fn exile_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    zones: ZoneSet,
) -> Result<Outcome<L>, Stop> {
    exile_times(run, player, zones, 1)
}

/// `player` chooses one of the cards `among` names that they own (see CR 608.2d), and it returns to
/// the battlefield under their control. Only a card that could be put there is offered (see
/// [CR 608.2d]): "The player can’t choose an option that’s illegal or impossible". The outcome is the
/// permanent it is.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn return_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    among: Objects,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let owned = (run.scene().objects(among))
        .filter(|slot| run.state().object(slot).owner() == Some(player));
    let mut able = Bitboard::EMPTY;
    let game = run.game();
    for slot in owned.one_per_stack().sorted(|slot| slot) {
        let types = game.state.copiable(slot).types(game.table);
        // It enters under its owner's control, which is what an Aura's enchant ability asks of.
        let entry = Entry::default();
        if !types.intersects(Types::INSTANT.union(Types::SORCERY))
            && !has_nothing_to_enchant(game.state, game.table, game.sink, slot, entry)?
        {
            able.insert(slot);
        }
    }
    if able.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::Choose)
        .most(1)
        .places(Place::Battlefield, Place::None);
    let picked = choices::pick(game, resolution, player, able, prompt)?;
    Ok(crate::zones::return_cards(run, Bitboard::single(picked))?)
}

/// "For each opponent, choose a land card that player owns exiled this way." The ability's
/// controller makes every choice as the instruction is reached (see [CR 608.2d]), in turn order
/// from the active player, and a sole candidate is chosen without a question. An owner of none of
/// them is passed over (see CR 609.3). The outcome is every card chosen, for the next instruction
/// to act on at once.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
pub(super) fn choose_for_each_owner<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    owners: Players,
    filter: Filter,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let scene = run.scene();
    let candidates = scene.passing(scene.objects(from), filter);
    let mut chosen = Bitboard::EMPTY;
    for owner in run.in_turn_order(owners) {
        let theirs = candidates.filter(|slot| run.state().object(slot).owner() == Some(owner));
        if theirs.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::Choose).most(1);
        chosen.insert(resolution.described_by(filter, |resolution| {
            choices::pick(game, resolution, you, theirs, prompt)
        })?);
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// The most objects a player is still asked about one at a time when all of them must be exiled.
const ASKED: u64 = 8;

/// [`exile_one`] `times` times, each choice made of what the player has then, so that a pass never
/// offers what the one before exiled. It ends once nothing is left (see CR 609.3), however much
/// larger `times` is.
///
/// When every object must go, only the order is left to choose. With more than [`ASKED`] of them
/// they are exiled together and unasked, since each answer takes one of the 32 entries of the
/// resolution's record ([`vellum_kernel::asking`]) and a loss of 40 life would need more than that.
pub(in crate::interpret) fn exile_times<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    zones: ZoneSet,
    times: u32,
) -> Result<Outcome<L>, Stop> {
    let mut exiled = Outcome::NOTHING;
    let Some(player) = run.one(player) else {
        return Ok(exiled);
    };
    let mut left = u64::from(times);
    while left > 0 {
        let own = candidates(run, player, zones);
        if own.is_empty() {
            break;
        }
        let all = run.state().each_token(own).count();
        let going = if all > ASKED && all <= left {
            left -= all;
            own
        } else {
            left -= 1;
            let (game, resolution) = run.resolving();
            // Another player's copy of the game may hold other cards in this hand, so the answer
            // is recorded as the object taken.
            let prompt = Prompt::exile_one_of_own();
            Bitboard::single(choices::pick_shown(game, resolution, player, own, prompt)?)
        };
        run.remember(going)?;
        let found = run.with_piles(going);
        exile(run.game(), player, going)?;
        let outcome = run.now_exiled(found)?;
        run.keep_exiled(outcome.objects);
        exiled = exiled.with(outcome)?;
    }
    Ok(exiled)
}
