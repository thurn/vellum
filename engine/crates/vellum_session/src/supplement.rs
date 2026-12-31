//! The Attraction decks and sticker sheets that players bring beside their decks.
//!
//! A new game, a room, a later game of a match and a loaded save all check them here, through
//! [`crate::ReplayFile::setup`], so none can accept what another refuses.

use vellum_engine::{CardTable, GameTable, Seat};
use vellum_module::{BuiltList, BuiltSupplement, DeckList, DeckRole, Format, Msg};
use vellum_protocol::{SeatSupplement, SupplementLists};

use crate::{ReplayFile, SessionError, StartGame};

fn refused(reason: Msg) -> SessionError {
    SessionError::Deck { reason }
}

fn read(cards: &CardTable, lists: &SupplementLists) -> Result<BuiltSupplement, Msg> {
    let list = |role, cards: &[(u8, String)]| BuiltList {
        role,
        cards: cards.to_vec(),
    };
    let lists = [
        list(DeckRole::Attractions, &lists.attractions),
        list(DeckRole::StickerSheets, &lists.sticker_sheets),
    ];
    BuiltSupplement::read(&lists, cards.attractions())
}

/// Reads and checks what one player brings, against the pool it was chosen from if there is one
/// ([`BuiltSupplement::check`]). An editor can ask this before it submits the lists.
///
/// # Errors
///
/// The first rule that the lists break, for the player to read.
pub fn check_supplement(
    cards: &CardTable,
    supplement: &SeatSupplement,
) -> Result<BuiltSupplement, Msg> {
    let pool = supplement.pool.as_ref().map(|pool| read(cards, pool));
    let built = read(cards, &supplement.lists)?;
    built.check(cards.attractions(), pool.transpose()?.as_ref())?;
    Ok(built)
}

/// What a deck of `lists` brings beside its cards.
#[must_use]
pub fn listed_supplement(lists: &[DeckList<'_>]) -> SupplementLists {
    let of = |role| {
        (lists.iter().filter(|list| list.role == role))
            .flat_map(|list| list.cards)
            .map(|&(copies, printing)| (copies, printing.to_owned()))
            .collect()
    };
    SupplementLists {
        attractions: of(DeckRole::Attractions),
        sticker_sheets: of(DeckRole::StickerSheets),
    }
}

/// What each seat brings, checked for a game of `seats` seats: nothing at all when nobody brings
/// anything, as in most games.
pub(crate) fn check_all(
    cards: &CardTable,
    format: Format,
    seats: usize,
    supplements: &[SeatSupplement],
) -> Result<Vec<BuiltSupplement>, SessionError> {
    if supplements.iter().all(SeatSupplement::is_empty) {
        return Ok(Vec::new());
    }
    if format.decks().contains(&DeckRole::SharedLibrary) {
        return Err(shared());
    }
    if supplements.len() > seats {
        return Err(refused(Msg::error_deck_supplement_seat()));
    }
    (supplements.iter())
        .map(|supplement| check_supplement(cards, supplement).map_err(refused))
        .collect()
}

/// Why a shared deck refuses a supplement: its cards have no owner to bring one.
pub(crate) fn shared() -> SessionError {
    refused(Msg::error_deck_supplement_shared())
}

/// Has each player of `table` bring their sticker sheets. Their Attraction decks are already in
/// it, because it numbers those cards ([`GameTable::with_supplements`]).
pub(crate) fn register_sheets(table: &mut GameTable, brought: &[BuiltSupplement]) {
    for (&player, supplement) in Seat::ALL.iter().zip(brought) {
        table.register_sheets(player, &supplement.sheets);
    }
}

impl StartGame {
    /// Replaces what the deck of each seat lists with what its player submitted. A seat with
    /// `None`, or past the end, keeps what its deck lists, and a limited player still chooses from
    /// the pool the mode dealt them.
    ///
    /// # Errors
    ///
    /// If a list is not legal, or the game has no such seat.
    pub fn bring(
        mut self,
        cards: &'static CardTable,
        submitted: &[Option<SupplementLists>],
    ) -> Result<Self, SessionError> {
        if submitted.iter().all(Option::is_none) {
            return Ok(self);
        }
        if self.supplements.len() < submitted.len() {
            self.supplements
                .resize_with(submitted.len(), Default::default);
        }
        for (seat, lists) in self.supplements.iter_mut().zip(submitted) {
            if let Some(lists) = lists {
                seat.lists.clone_from(lists);
            }
        }
        // The table reports a printing whose card the engine cannot play.
        ReplayFile::dealt(&self).setup(cards)?;
        Ok(self)
    }
}
