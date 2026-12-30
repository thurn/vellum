//! Returning a set of cards chosen as the instruction is followed
//! ([`vellum_card::ChoiceEffect::ReturnByPermanentType`] and
//! [`vellum_card::ChoiceEffect::ReturnWithinPower`]).
//!
//! Implements: none. The rules on these choices and on moving cards belong to other modules.

use vellum_card::prompt::Place;
use vellum_card::{Amount, Filter, Objects, Players, Prompt, Purpose, Stat, Types};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use vellum_kernel::layout::Queue as _;
use crate::state::{Zone, ZoneKey};
use crate::decision::{OPTIONS, Opt};

/// The permanent types (see CR 110.4).
const PERMANENT_TYPES: [Types; 6] = [
    Types::ARTIFACT,
    Types::BATTLE,
    Types::CREATURE,
    Types::ENCHANTMENT,
    Types::LAND,
    Types::PLANESWALKER,
];

fn prompt() -> Prompt {
    Prompt::new(Purpose::Choose)
        .most(1)
        .places(Place::Battlefield, Place::None)
}

/// For each permanent type, `player` chooses up to one card of that type in their graveyard, and
/// the chosen cards return together (see CR 608.2d). A card of two types is offered for each.
#[cold]
#[inline(never)]
pub(super) fn by_permanent_type<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let mut chosen = Bitboard::EMPTY;
    for ty in PERMANENT_TYPES {
        let graveyard = run.state().zone(ZoneKey::Of(player, Zone::Graveyard));
        let filter = Filter::Types(ty);
        let candidates = run
            .scene()
            .passing(run.state().only_cards(graveyard), filter);
        if candidates.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        // A card already chosen is collapsed apart from its twins: taking it again returns
        // one card, and taking a twin returns two.
        let distinct = crate::engine::collapse(game.state, candidates & !chosen)
            | crate::engine::collapse(game.state, candidates & chosen);
        let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
        list.push(Opt::Done)?;
        for slot in distinct.sorted(|slot| slot) {
            list.push(Opt::Object(slot))?;
        }
        let picked = resolution.described_by(filter, |resolution| {
            choices::pick_among(game, resolution, player, list, prompt())
        })?;
        if let Opt::Object(slot) = picked {
            chosen.insert(slot);
        }
    }
    Ok(crate::zones::return_cards(run, chosen)?)
}

/// The controller chooses any number of the cards `among` names whose total power is `most` or
/// less, and they return together (see CR 608.2d). A card is offered while the cards left of
/// negative power could still bring the total down to the bound, and the choice may end only
/// while the total is within it.
#[cold]
#[inline(never)]
pub(super) fn within_power<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
    most: Amount,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let most = run.scene().value(most)?;
    let mut left = run.scene().objects(among);
    // "Other" cards of a dies ability leave out the card its source became.
    if matches!(among, Objects::Other(_)) {
        left = left
            & !run
                .scene()
                .objects(Objects::TriggeredOnIn(vellum_card::Zone::Graveyard));
    }
    let mut chosen = Bitboard::EMPTY;
    let mut total = 0_i64;
    loop {
        let (mut lowering, mut offered) = (0_i64, Bitboard::EMPTY);
        {
            let (game, _) = run.resolving();
            let (s, t) = (&*game.state, game.table);
            for slot in left.sorted(|slot| slot) {
                lowering = lowering.saturating_add(s.filter_stat(t, slot, Stat::Power).min(0));
            }
            for slot in left.sorted(|slot| slot) {
                let power = s.filter_stat(t, slot, Stat::Power);
                let others = lowering.saturating_sub(power.min(0));
                if total.saturating_add(power).saturating_add(others) <= most {
                    offered.insert(slot);
                }
            }
        }
        if offered.is_empty() {
            break;
        }
        let (game, resolution) = run.resolving();
        // Choosing none is always allowed: "any number" includes zero (see CR 107.1c).
        let picked = if total <= most || chosen.is_empty() {
            choices::pick_or_end(game, resolution, you, offered, prompt())?
        } else {
            Some(choices::pick(game, resolution, you, offered, prompt())?)
        };
        let Some(slot) = picked else { break };
        total = total.saturating_add(game.state.filter_stat(game.table, slot, Stat::Power));
        chosen.insert(slot);
        left.remove(slot);
    }
    Ok(crate::zones::return_cards(run, chosen)?)
}
