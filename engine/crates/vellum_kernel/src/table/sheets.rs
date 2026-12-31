//! The sticker sheets that each player registered for the game, and the game indices of the
//! definitions that hold the abilities of their stickers.
//!
//! Implements: none. Keeps what the host submitted, for the rules that choose among them.

use vellum_card::{Ability, CardDef, GrantIx, SheetId, Supplement};

use super::{Capability, CardTable, GameTable};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::GrantRef;

/// Adds to `defs` the definition that holds the abilities of each sheet in `supplements`
/// ([`vellum_card::SheetEntry::card`]), so that the game's capabilities and listeners cover them.
/// Nothing for a sheet whose abilities nobody has written.
pub(super) fn gather(
    cards: &'static CardTable,
    supplements: &[Supplement<'_>],
    defs: &mut Vec<&'static CardDef>,
) {
    for sheet in supplements.iter().flat_map(|given| given.sheets) {
        if let Some(def) = cards.sheet(*sheet).map(|sheet| sheet.card)
            && !defs.iter().any(|&known| std::ptr::eq(known, def))
        {
            defs.push(def);
        }
    }
}

impl GameTable {
    /// Has `player` bring `sheets` to the game, in the order submitted, which whoever built the
    /// table has checked: at least ten different ones, or up to three of a limited pool (see
    /// CR 123.2a and see CR 123.2b). A sheet listed twice is two sheets.
    ///
    /// The game has the abilities of their ability stickers only if it was built with the same
    /// sheets ([`GameTable::with_supplements`], which registers them itself).
    pub fn register_sheets(&mut self, player: Seat, sheets: &[SheetId]) {
        self.sheets[player.index()] = sheets.to_vec();
        // Every sheet has name stickers, whose words the queries of names must read.
        if !sheets.is_empty() {
            self.capabilities |= Capability::SetsNames.bit();
        }
    }

    /// The sheets `player` brought, of which the rules choose three as the game begins if there are
    /// more.
    pub fn registered_sheets(&self, player: Seat) -> &[SheetId] {
        &self.sheets[player.index()]
    }

    /// Whether any player brought sticker sheets.
    pub fn has_sheets(&self) -> bool {
        self.sheets.iter().any(|sheets| !sheets.is_empty())
    }

    /// The abilities of the ability sticker at `slot` of `sheet`, in printed order, each as one
    /// that a definition of this game grants. None for a sticker of another kind, and none where the
    /// game has no rules text for it.
    #[cold]
    pub fn sticker_grants<L: Layout>(
        &self,
        sheet: SheetId,
        slot: u8,
    ) -> impl Iterator<Item = GrantRef<L>> + '_ {
        let text = self.cards.sheet(sheet);
        let first = match slot.checked_sub(SheetId::FIRST_ABILITY) {
            Some(1) => text.map_or(0, |text| text.entry.abilities[0].len()),
            _ => 0,
        };
        (text
            .and_then(|text| self.index_of::<L::Card>(text.card))
            .into_iter())
        .flat_map(move |card| {
            (first..first + self.sticker_abilities(sheet, slot).len()).map(move |i| GrantRef {
                card,
                grant: GrantIx::new(u8::try_from(i).expect("a few abilities on a sheet")),
            })
        })
    }

    /// The abilities printed on the ability sticker at `slot` of `sheet`. None for a sticker of
    /// another kind, or if nobody has written them.
    pub fn sticker_abilities(&self, sheet: SheetId, slot: u8) -> &'static [Ability] {
        let place = usize::from(slot.wrapping_sub(SheetId::FIRST_ABILITY));
        (self.cards.sheet(sheet))
            .and_then(|text| text.entry.abilities.get(place).copied())
            .unwrap_or(&[])
    }
}
