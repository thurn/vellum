//! The static card table: every card the program knows, by name.
//!
//! Implements: none. Indexes supported card definitions by name.

use vellum_card::{
    AttractionCard, AttractionPrint, CardDef, DeckEntry, FaceIx, SheetCard, SheetId,
};

/// Every card the program knows, built once and shared by every thread as a `&'static`: the
/// cards written in files, which [`CardTable::cards`] lists, and the cards complete from the
/// card store, whose definitions the build writes with no file (`vellum_card_build`'s
/// `complete`). [`CardTable::get`] finds either. Tests, generators and sweeps walk only
/// [`CardTable::cards`], so a few hundred store cards add nothing to them; a game numbers its
/// cards from its decklists (`GameTable`), so neither list's order reaches a game.
#[derive(Debug)]
pub struct CardTable {
    cards: Listing,
    from_store: Listing,
    /// The table [`CardTable::overriding`] puts this one's cards in front of: it finds every
    /// name this table's cards do not have, and its store is this table's.
    base: Option<&'static CardTable>,
    /// Each name's first card, built on first use by [`CardTable::get`]. Never iterated: the order
    /// the engine sees is [`CardTable::cards`]'s.
    by_name: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static CardDef>>,
    /// Each back face's name and its card, built on first use by [`CardTable::card_named`], in a
    /// game where some object has the names of all cards of a kind.
    by_back_face: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static CardDef>>,
    /// The shortcut entries written for these cards ([`vellum_card::ShortcutDef`]): the loops the
    /// session runs as shortcuts and the agents run in their trial runs.
    shortcuts: &'static [&'static vellum_card::ShortcutDef],
    /// Every printing of an Attraction, each at its number ([`AttractionPrint`]).
    attractions: &'static [AttractionCard],
    /// The rules text of each sticker sheet, at the sheet's insert number less one.
    sheets: &'static [Option<SheetCard>],
}

/// One of a [`CardTable`]'s two lists of cards: one slice, or the slices of several crates
/// joined the first time they are read.
///
/// Joining them into one array at compile time made `vellum_cards`, which Cargo rebuilds
/// whenever any set crate changes, spend 0.4 s evaluating 50,000 entries on every rebuild
/// after a card edit in the scale rehearsal (`just scale`). Joining them in a running program
/// takes microseconds.
#[derive(Debug)]
enum Listing {
    Whole(&'static [&'static CardDef]),
    Parts(
        &'static [&'static [&'static CardDef]],
        std::sync::OnceLock<&'static [&'static CardDef]>,
    ),
}

impl Listing {
    fn all(&self) -> &'static [&'static CardDef] {
        match self {
            Listing::Whole(cards) => cards,
            Listing::Parts([only], _) => only,
            Listing::Parts(parts, joined) => joined.get_or_init(|| {
                // Made once for a table that lives as long as the program, as a `static` does.
                Vec::leak(parts.iter().flat_map(|part| part.iter().copied()).collect())
            }),
        }
    }
}

impl CardTable {
    /// A table of the cards written in files alone.
    pub const fn new(cards: &'static [&'static CardDef]) -> Self {
        Self::with_store(cards, &[])
    }

    /// A table of the cards written in files, `cards`, and those complete from the card store,
    /// `from_store`. A card of both names is found as its file defines it.
    pub const fn with_store(
        cards: &'static [&'static CardDef],
        from_store: &'static [&'static CardDef],
    ) -> Self {
        Self::of(Listing::Whole(cards), Listing::Whole(from_store))
    }

    /// [`CardTable::with_store`] over each set crate's cards, `cards`, and each one's cards
    /// complete from the card store, `from_store`, in order: what a registry over many crates
    /// builds.
    pub const fn of_parts(
        cards: &'static [&'static [&'static CardDef]],
        from_store: &'static [&'static [&'static CardDef]],
    ) -> Self {
        Self::of(
            Listing::Parts(cards, std::sync::OnceLock::new()),
            Listing::Parts(from_store, std::sync::OnceLock::new()),
        )
    }

    /// [`CardTable::of_parts`] with the shortcut entries written for its cards, `shortcuts`.
    pub const fn of_parts_with_shortcuts(
        cards: &'static [&'static [&'static CardDef]],
        from_store: &'static [&'static [&'static CardDef]],
        shortcuts: &'static [&'static vellum_card::ShortcutDef],
    ) -> Self {
        let mut table = Self::of_parts(cards, from_store);
        table.shortcuts = shortcuts;
        table
    }

    const fn of(cards: Listing, from_store: Listing) -> Self {
        Self {
            cards,
            from_store,
            base: None,
            by_name: std::sync::OnceLock::new(),
            by_back_face: std::sync::OnceLock::new(),
            shortcuts: &[],
            attractions: &[],
            sheets: &[],
        }
    }

    /// This table with the catalog `attractions` of every printing of an Attraction.
    #[must_use]
    pub const fn with_attractions(mut self, attractions: &'static [AttractionCard]) -> Self {
        self.attractions = attractions;
        self
    }

    /// This table with `sheets`, the rules text of each sticker sheet at its insert number less one.
    #[must_use]
    pub const fn with_sheets(mut self, sheets: &'static [Option<SheetCard>]) -> Self {
        self.sheets = sheets;
        self
    }

    /// The rules text of `sheet`, or `None` while nobody has written it. For a table
    /// [`CardTable::overriding`] another it is its base's.
    pub fn sheet(&self, sheet: SheetId) -> Option<SheetCard> {
        match self.base {
            Some(base) => base.sheet(sheet),
            None => (self.sheets.get(usize::from(sheet.number() - 1)).copied()).flatten(),
        }
    }

    /// Every printing of an Attraction, by number: for a table [`CardTable::overriding`] another,
    /// its base's.
    pub fn attractions(&self) -> &'static [AttractionCard] {
        match self.base {
            Some(base) => base.attractions(),
            None => self.attractions,
        }
    }

    /// What the catalog says of the printing `print`, if it has it.
    pub fn attraction(&self, print: AttractionPrint) -> Option<&'static AttractionCard> {
        self.attractions().get(usize::from(print.0))
    }

    /// The shortcut entries written for these cards: for a table [`CardTable::overriding`]
    /// another, its base's.
    pub fn shortcuts(&self) -> &'static [&'static vellum_card::ShortcutDef] {
        match self.base {
            Some(base) => base.shortcuts(),
            None => self.shortcuts,
        }
    }

    /// A table of `cards` in front of `base`: [`CardTable::get`] finds a name among `cards`
    /// first and in `base` after, and the store is `base`'s. A test that plays a changed
    /// definition of a card in place of the real one builds one of these for each change,
    /// without building a lookup over the whole card store each time.
    pub fn overriding(base: &'static CardTable, cards: &'static [&'static CardDef]) -> Self {
        Self {
            base: Some(base),
            ..Self::new(cards)
        }
    }

    /// The card called `name`: the first of that name among [`CardTable::cards`], as a scan
    /// would find it, else the card complete from the store of that name. A decklist's entry with
    /// marked colors ([`DeckEntry`]) finds the card it marks.
    pub fn get(&self, name: &str) -> Option<&'static CardDef> {
        self.named(name).or_else(|| {
            let entry = DeckEntry::read(name);
            (entry.name != name).then(|| self.named(entry.name))?
        })
    }

    fn named(&self, name: &str) -> Option<&'static CardDef> {
        if let Some(base) = self.base {
            let known = base.named(name);
            let canonical = known.map_or(name, |card| card.name);
            return self
                .cards()
                .iter()
                .copied()
                .find(|card| card.name == name || card.name == canonical)
                .or(known);
        }
        self.by_name
            .get_or_init(|| {
                let (cards, from_store) = (self.cards(), self.from_store());
                let mut map =
                    std::collections::HashMap::with_capacity(cards.len() + from_store.len());
                for &card in cards.iter().chain(from_store) {
                    map.entry(card.name).or_insert(card);
                }
                for &card in cards.iter().chain(from_store) {
                    if card.shape.is_split() {
                        for face in [FaceIx::FRONT, FaceIx::BACK] {
                            map.entry(card.face_name(face)).or_insert(card);
                        }
                    }
                }
                map
            })
            .get(name)
            .copied()
    }

    /// The card that has the name `name`, of its front face, of a half of a split card or of the back
    /// face of a double-faced card. A token's name is no card's.
    #[cold]
    #[inline(never)]
    pub fn card_named(&self, name: &str) -> Option<&'static CardDef> {
        self.named(name).or_else(|| {
            let double_faced = |cards: &[&'static CardDef]| {
                (cards.iter().copied())
                    .filter(|card| card.shape.is_double_faced())
                    .map(|card| (card.face_name(FaceIx::BACK), card))
                    .collect::<std::collections::HashMap<_, _>>()
            };
            if let Some(base) = self.base {
                return (double_faced(self.cards()).get(name).copied())
                    .or_else(|| base.card_named(name));
            }
            self.by_back_face
                .get_or_init(|| {
                    let mut backs = double_faced(self.from_store());
                    backs.extend(double_faced(self.cards()));
                    backs
                })
                .get(name)
                .copied()
        })
    }

    /// Every card of the table: those written in files and those complete from the store.
    pub(crate) fn every_card(&self) -> impl Iterator<Item = &'static CardDef> {
        let base = self.base.map_or(&[] as &[_], CardTable::cards);
        (self.cards().iter().chain(base).chain(self.from_store())).copied()
    }

    /// The cards written in files, which tests, generators and sweeps walk.
    #[inline]
    pub fn cards(&self) -> &'static [&'static CardDef] {
        self.cards.all()
    }

    /// The cards complete from the card store, with no file: found by [`CardTable::get`] and
    /// walked by nothing that runs over every card.
    #[inline]
    pub fn from_store(&self) -> &'static [&'static CardDef] {
        match self.base {
            Some(base) => base.from_store(),
            None => self.from_store.all(),
        }
    }
}
