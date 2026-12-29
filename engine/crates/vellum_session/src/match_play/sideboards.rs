//! Canonical pools and deal preflight for a sideboard break.

use std::cmp::Reverse;

use vellum_card::{Colors, mana::devotion_symbols};
use vellum_engine::{CardTable, Format, GameTable, LargeSlot, SlotId};
use vellum_protocol::match_play::{CardCounts, DeckSplit, SideboardError};
use vellum_protocol::sideboard::{MATCH_BASICS, SideboardCommit, SideboardPool};

use crate::ai::sideboard_strategy;
use crate::perturb::Dealt;
use crate::replay::resolve_list;
use crate::{ReplayFile, Seat, SessionError, StartGame};

/// The pools and dealable fallbacks for both seats at one sideboard break.
#[derive(Clone, Debug)]
pub struct MatchSideboards {
    cards: &'static CardTable,
    replay: ReplayFile,
    pools: [SideboardPool; 2],
    fallbacks: [SideboardCommit; 2],
}

impl MatchSideboards {
    /// Builds from the already resolved game one and the two post-settlement drafts.
    pub fn new(
        cards: &'static CardTable,
        opening: &StartGame,
        drafts: &[DeckSplit; 2],
    ) -> Result<Self, SideboardError> {
        if opening.format != Format::CONSTRUCTED || opening.decks.len() != 2 {
            return Err(SideboardError::Unavailable);
        }
        let drafts = canonical_drafts(cards, drafts)?;
        Self::from_canonical(cards, opening, &drafts)
    }

    pub(super) fn from_canonical(
        cards: &'static CardTable,
        opening: &StartGame,
        drafts: &[DeckSplit; 2],
    ) -> Result<Self, SideboardError> {
        let rules = opening.format.rules();
        let min_main = rules.minimum_deck.ok_or(SideboardError::Unavailable)?;
        let make_pool = |draft: &DeckSplit| {
            SideboardPool::new(draft, min_main, u16::from(rules.maximum_sideboard))
        };
        let pools = [make_pool(&drafts[0])?, make_pool(&drafts[1])?];
        let fallback = |index: usize| {
            let pool = &pools[index];
            let basic = if pool.constraints().basic_land_deficit == 0 {
                MATCH_BASICS[0]
            } else {
                preferred_basic(cards, &opening.decks[index])?
            };
            pool.fallback(basic, LargeSlot::DECK_SLOTS as u16)
        };
        let fallbacks = [fallback(0)?, fallback(1)?];
        let replay = ReplayFile::dealt(opening);
        preflight(cards, &replay, [&fallbacks[0].split, &fallbacks[1].split])?;
        Ok(Self {
            cards,
            replay,
            pools,
            fallbacks,
        })
    }

    /// The viewer's pool, from which the session takes the constraints for the break.
    pub fn pool(&self, seat: Seat) -> Option<&SideboardPool> {
        self.pools.get(usize::from(seat.get()))
    }

    /// The deterministic fallback for this seat, including any match-only basic additions.
    pub fn fallback(&self, seat: Seat) -> Option<&SideboardCommit> {
        self.fallbacks.get(usize::from(seat.get()))
    }

    /// Recommends a committed split for an AI seat using the public registration.
    /// Call before accepting the human's submission. Both the recommendation and
    /// its validation are independent of anything in the editor.
    pub fn recommend_for_ai(&self, seat: Seat) -> Option<SideboardCommit> {
        sideboard_strategy(self.cards, &self.replay, self, seat)
    }

    /// Validates a proposed split for the seat authenticated by the host. Checks the
    /// actual pair if the other seat has locked, or uses its fallback otherwise.
    pub fn validate(
        &self,
        seat: Seat,
        main: &[(u8, String)],
        basic_additions: &[(u8, String)],
        other_locked: Option<&DeckSplit>,
    ) -> Result<SideboardCommit, SideboardError> {
        self.validate_deal(seat, main, basic_additions, other_locked)
            .map(|(commit, _)| commit)
    }

    /// Also returns the dealt table so the AI can check whether its companions are eligible.
    pub(crate) fn validate_deal(
        &self,
        seat: Seat,
        main: &[(u8, String)],
        basic_additions: &[(u8, String)],
        other_locked: Option<&DeckSplit>,
    ) -> Result<(SideboardCommit, (GameTable, Dealt)), SideboardError> {
        let pool = self.pool(seat).ok_or(SideboardError::Unavailable)?;
        let main = canonical_counts(self.cards, main)?;
        let basics = canonical_counts(self.cards, basic_additions)?;
        let committed = pool.validate(&main, &basics)?;
        let index = usize::from(seat.get());
        let mut pair = [&self.fallbacks[0].split, &self.fallbacks[1].split];
        pair[index] = &committed.split;
        if let Some(other) = other_locked {
            pair[1 - index] = other;
        }
        let dealt = preflight(self.cards, &self.replay, pair)?;
        Ok((committed, dealt))
    }
}

/// Scores the colored symbols in the registered main, weighted by copies. The first color
/// in display order wins a tie, including a deck that asks for no colored mana.
fn preferred_basic(
    cards: &CardTable,
    registered_main: &[(u8, String)],
) -> Result<&'static str, SideboardError> {
    let mut demand = [0_u64; MATCH_BASICS.len()];
    for &(count, ref name) in registered_main {
        let card = cards
            .get(name)
            .ok_or_else(|| SideboardError::OutsidePool { name: name.clone() })?;
        for face in card.face_ixs() {
            for (score, color) in demand.iter_mut().zip(Colors::EACH) {
                *score +=
                    u64::from(count) * u64::from(devotion_symbols(card.face(face).cost, color));
            }
        }
    }
    let (index, _) = demand
        .into_iter()
        .enumerate()
        .max_by_key(|&(index, score)| (score, Reverse(index)))
        .expect("there are five basic lands");
    Ok(MATCH_BASICS[index])
}

pub(super) fn canonical_drafts(
    cards: &CardTable,
    drafts: &[DeckSplit; 2],
) -> Result<[DeckSplit; 2], SideboardError> {
    let canonical = |draft: &DeckSplit| -> Result<_, SideboardError> {
        Ok(DeckSplit {
            main: canonical_counts(cards, &draft.main)?,
            sideboard: canonical_counts(cards, &draft.sideboard)?,
        })
    };
    Ok([canonical(&drafts[0])?, canonical(&drafts[1])?])
}

fn canonical_counts(
    cards: &CardTable,
    rows: &[(u8, String)],
) -> Result<CardCounts, SideboardError> {
    resolve_list(cards, rows)
        .map(|canonical| {
            canonical
                .into_iter()
                .map(|(count, name)| (count, name.to_owned()))
                .collect()
        })
        .map_err(deal_error)
}

fn preflight(
    cards: &'static CardTable,
    opening: &ReplayFile,
    splits: [&DeckSplit; 2],
) -> Result<(GameTable, Dealt), SideboardError> {
    let mut replay = opening.clone();
    replay.decks = splits.iter().map(|split| split.main.clone()).collect();
    replay.sideboards = splits.iter().map(|split| split.sideboard.clone()).collect();
    replay.setup(cards).map_err(deal_error)
}

fn deal_error(error: SessionError) -> SideboardError {
    match error {
        SessionError::UnknownCard { name } => SideboardError::OutsidePool { name },
        SessionError::Deck { reason } => SideboardError::Undealable { reason },
        error => SideboardError::Session { error },
    }
}
