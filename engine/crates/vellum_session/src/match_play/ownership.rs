//! Match ownership follows the finished game's settlement. The table's card indices
//! expire with the game, so only canonical names and absolute seat numbers survive.

use serde::{Deserialize, Serialize};
use vellum_engine::{GameTable, Layout, State};
use vellum_protocol::match_play::{CardCounts, DeckSplit, MatchChange, MatchPhase, SideboardError};

use super::sideboards::canonical_drafts;
use super::{GameResult, MatchSideboards, MatchState};
use crate::protocol::Side;
use crate::{ReplayFile, Seat, SessionId};

/// One physical copy. Opposite transfers of the same name remain separate records.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnershipTransfer {
    pub name: String,
    pub from: u8,
    pub to: u8,
}

impl GameResult {
    /// Public changes for one of the two seats, independent of either private draft.
    pub fn changes_for(&self, viewer: Seat) -> Vec<MatchChange> {
        let side = |seat| {
            if seat == viewer.get() {
                Side::YOU
            } else {
                Side::OPPONENT
            }
        };
        let mut changes: Vec<_> = self
            .transfers
            .iter()
            .map(|transfer| MatchChange::OwnershipTransfer {
                name: transfer.name.clone(),
                from: side(transfer.from),
                to: side(transfer.to),
            })
            .collect();
        if let Some(cards) = self
            .basic_additions
            .get(viewer.index())
            .filter(|cards| !cards.is_empty())
        {
            changes.push(MatchChange::BasicLandsAdded {
                side: Side::YOU,
                cards: cards.clone(),
            });
        }
        changes
    }
}

#[derive(Clone, Debug)]
pub struct SettledPools {
    pub game: SessionId,
    pub drafts: [DeckSplit; 2],
    /// A final game still changes ownership, but needs no further deal.
    pub sideboards: Option<MatchSideboards>,
}

impl MatchState {
    /// Accepts a finished board once. A stale or unfinished game changes nothing.
    /// Prepare both drafts and check the next deal before publishing even the score.
    pub fn finish_board<L: Layout>(
        &mut self,
        game: SessionId,
        replay: &ReplayFile,
        table: &GameTable,
        state: &State<L>,
    ) -> Result<bool, SideboardError> {
        let Some(mut result) = self.result(game, state.outcome(), replay) else {
            return Ok(false);
        };
        if state.in_subgame() || state.seated().count() != 2 {
            return Ok(false);
        }

        // Settlement includes the ante once (see [CR 407.2](https://yawgatog.com/resources/magic-rules/#R4072)):
        // "At the end of the game, the winner becomes the owner of all the cards in the ante zone."
        let cards = table.cards();
        let mut drafts = canonical_drafts(cards, &self.committed)?;
        for transfer in state.settlement() {
            let name = table.def(transfer.card).name;
            let source = drafts
                .get_mut(transfer.from.index())
                .ok_or(SideboardError::Unavailable)?;
            if !take(&mut source.main, name) && !take(&mut source.sideboard, name) {
                return Err(SideboardError::OutsidePool {
                    name: name.to_owned(),
                });
            }
            result.transfers.push(OwnershipTransfer {
                name: name.to_owned(),
                from: transfer.from.get(),
                to: transfer.to.get(),
            });
        }
        // No incoming copy can satisfy an outgoing transfer from the previous split.
        for transfer in &result.transfers {
            let target = drafts
                .get_mut(usize::from(transfer.to))
                .ok_or(SideboardError::Unavailable)?;
            let side = &mut target.sideboard;
            if let Some((count, _)) = side
                .iter_mut()
                .find(|(n, name)| *n < u8::MAX && name == &transfer.name)
            {
                *count += 1;
            } else {
                side.push((1, transfer.name.clone()));
            }
        }

        let sideboards = if self.phase_after(result.outcome) == MatchPhase::Finished {
            None
        } else {
            Some(MatchSideboards::from_canonical(
                cards,
                &self.opening,
                &drafts,
            )?)
        };
        let settled = SettledPools {
            game,
            drafts,
            sideboards,
        };
        self.record(result, Some(settled));
        Ok(true)
    }
}

fn take(pile: &mut CardCounts, name: &str) -> bool {
    let Some(index) = pile.iter().position(|(n, card)| *n > 0 && card == name) else {
        return false;
    };
    pile[index].0 -= 1;
    if pile[index].0 == 0 {
        pile.remove(index);
    }
    true
}
