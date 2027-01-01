//! What the rules and the AI ask of a built [`GameTable`]: its cards, their faces and facts, and
//! which mechanics the game can use.
//!
//! Implements: none. Reads the table that the parent module builds.

use vellum_card::{CardDef, FaceIx, PlayerDesignation, Words};

use super::{Capability, CardTable, FaceFacts, GameIndex, GameTable};
use crate::event::Replaces;
use crate::format::Format;
use crate::ids::CardId;
use crate::layout::Layout;
use crate::rule_changes::Rules;
use crate::subtypes::{GameSubtypes, SubtypeNumbers};

impl GameTable {
    /// The checked rules shared by every state dealt from this table.
    #[inline]
    pub const fn format(&self) -> Format {
        self.format
    }

    /// The numbers of the subtypes the cards of the game name, which a permanent's
    /// [`GameSubtypes`] is read by.
    #[inline]
    pub fn subtypes(&self) -> &SubtypeNumbers {
        &self.subtypes
    }

    /// The printed subtypes of the face `face` of the card at `card` by the game's numbers: found
    /// once per game for its first two faces, and from the face itself for any other. A face-down
    /// permanent has none (see [CR 708.2a]): it "becomes a 2/2 face-down creature with no text, no
    /// name, no subtypes, and no mana cost." One that an effect listed a subtype for has that one.
    ///
    /// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
    #[inline]
    pub fn face_subtypes(&self, card: impl CardId, face: FaceIx) -> GameSubtypes {
        match self.face_subtypes[card.index()].get(usize::from(face.get())) {
            Some(&subtypes) => subtypes,
            None if matches!(face, FaceIx::DOWN | FaceIx::DOWN_WARD) => GameSubtypes::NONE,
            None => self
                .subtypes
                .of(self.def(card).face(face).subtypes.read(&Words::NONE)),
        }
    }

    /// The game index of [`vellum_card::FACE_DOWN_COPY`], the card a copy of a face-down permanent copies,
    /// as a state of layout `L` stores it.
    ///
    /// It is kept in each layout's width and read with one load, not converted: it is asked
    /// on the rare path of [`crate::Copiable::record`], which is inlined into the layers'
    /// scan of every permanent, where a conversion and its check cost the rollout benchmark
    /// 0.1% of its instructions.
    #[inline]
    pub fn face_down_copy<L: Layout>(&self) -> L::Card {
        L::of::<GameIndex>(self.face_down_copy.0, self.face_down_copy.1)
    }

    /// The game index of [`vellum_card::FACE_DOWN_WARD_CARD`], whose one face is a cloaked or
    /// disguised permanent's ([`FaceIx::DOWN_WARD`]), as a state of layout `L` stores it: what
    /// the triggers of such a permanent are found in, and what a copy of it copies. Only a game
    /// with a card that cloaks or has disguise has such a permanent, and the table.
    #[inline]
    pub fn face_down_ward<L: Layout>(&self) -> L::Card {
        let (small, large) = self
            .face_down_ward
            .expect("a face-down permanent with ward in a game whose cards make one");
        L::of::<GameIndex>(small, large)
    }

    /// The game index of [`vellum_card::FACE_DOWN_ARTIFACT_5_5_CARD`].
    #[inline]
    pub fn face_down_artifact<L: Layout>(&self) -> L::Card {
        let (s, l) = self
            .face_down_artifact
            .expect("a face-down 5/5 in a game whose cards make one");
        L::of::<GameIndex>(s, l)
    }

    /// The game index of [`vellum_card::FACE_DOWN_LAND_CARDS`]`[index]`.
    #[inline]
    pub fn face_down_land<L: Layout>(&self, index: usize) -> L::Card {
        let (s, l) = self.face_down_lands[index].expect("face-down basic land");
        L::of::<GameIndex>(s, l)
    }

    /// The game index of [`vellum_card::FACE_DOWN_TYPED_CARDS`]`[index]`.
    #[inline]
    pub fn face_down_typed<L: Layout>(&self, index: usize) -> L::Card {
        let (s, l) = self.face_down_typed[index]
            .expect("a face-down creature with a type in a game whose cards make one");
        L::of::<GameIndex>(s, l)
    }

    /// The game index of [`vellum_card::FACE_DOWN_SPEC_CARDS`]`[index]`, where the abilities of such a
    /// permanent are found.
    #[inline]
    pub fn face_down_spec<L: Layout>(&self, index: usize) -> L::Card {
        let (s, l) = self.face_down_specs[index]
            .expect("a face-down creature with abilities in a game whose cards make one");
        L::of::<GameIndex>(s, l)
    }

    /// The game index of the definition that holds the abilities of `designation`
    /// ([`vellum_card::Shape::Designation`]), as a state of layout `L` stores it, if the game
    /// has it.
    #[inline]
    pub fn designation_card<L: Layout>(&self, designation: PlayerDesignation) -> Option<L::Card> {
        self.designations[designation.index()]
            .map(|(small, large)| L::of::<GameIndex>(small, large))
    }

    /// The game index of the definition that holds the inherent triggered ability of speed
    /// ([`vellum_card::designations::SPEED`]), as a state of layout `L` stores it, if the game
    /// has it: every game with a card that gives a player speed.
    #[inline]
    pub fn speed_card<L: Layout>(&self) -> Option<L::Card> {
        self.speed
            .map(|(small, large)| L::of::<GameIndex>(small, large))
    }

    /// The game index of a card or token, if the game can contain it.
    pub fn index_of<C: CardId>(&self, def: &CardDef) -> Option<C> {
        self.defs
            .iter()
            .position(|d| std::ptr::eq(*d, def))
            .map(C::from_index)
    }

    /// The kinds of event the static abilities of the card at `card` replace. The crate's own:
    /// others ask [`crate::Copiable::may_replace`], which is nothing for a face-down permanent.
    #[inline]
    pub(crate) fn replaces(&self, card: impl CardId) -> Replaces {
        self.replaces[card.index()]
    }

    /// The facts of the face `face` of the card at `card`: found once per game for its first
    /// two faces, and read from the face itself for any other, or face down.
    #[inline]
    pub fn facts(&self, card: impl CardId, face: FaceIx) -> FaceFacts {
        match self.faces[card.index()].get(usize::from(face.get())) {
            Some(&facts) => facts,
            None => FaceFacts::in_game(self.def(card).face(face), self.capabilities),
        }
    }

    /// The rule changes the static abilities of any face of the card at `card` make: more
    /// than the face that is up may, so a set to skip a card by and nothing else. The
    /// crate's own: others ask [`crate::Copiable::rules`] and
    /// [`crate::Copiable::player_rules`].
    #[inline]
    pub(crate) fn may_have_rules(&self, card: impl CardId) -> Rules {
        self.rules[card.index()]
    }

    /// The rule changes the static abilities of `face` of the card at `card` make: found
    /// once per game for its first two faces, and read from the face itself for any other,
    /// or face down.
    #[inline]
    pub(crate) fn face_rules(&self, card: impl CardId, face: FaceIx) -> Rules {
        match self.face_rules[card.index()].get(usize::from(face.get())) {
            Some(&rules) => rules,
            None => self.rule_changes.of_face(self.def(card).face(face)),
        }
    }

    /// The kinds of event any card of this game replaces, and whether any changes a rule for
    /// players.
    #[inline]
    pub fn replaces_any(&self) -> Replaces {
        self.replaces_any
    }

    /// The kinds of event of [`GameTable::replaces_any`] whose every replacement is a static ability
    /// that works only on the battlefield: while no permanent there has one ([`State::replacing`]),
    /// nothing replaces such an event. Only the kinds that a game with one rare card has to be ready
    /// to ask about are looked for: damage, and moves whose replacement a player chooses.
    #[inline]
    pub fn replaces_only_in_play(&self) -> Replaces {
        self.replaces_only_in_play
    }

    /// Whether a card of the game has an activated ability that may do nothing.
    #[inline]
    pub fn needy(&self) -> bool {
        self.needy
    }

    /// Whether a [`crate::Large`] game may keep identical tokens as one token stack, and
    /// identical copies of a spell as one batched stack entry ([`crate::stacks`]). True but in
    /// the layout comparison ([`GameTable::without_batches`]).
    #[inline]
    pub fn batches(&self) -> bool {
        self.batches
    }

    /// This table, with each token and spell copy in a slot of its own as in [`crate::Small`], for
    /// tests that compare the layouts slot by slot, and with each identical trigger waiting
    /// apart ([`crate::State::queue_trigger_apart`]).
    #[must_use]
    pub fn without_batches(&self) -> Self {
        Self {
            batches: false,
            ..self.clone()
        }
    }

    /// The shortcut entries of the card table whose every piece is a card of this game: the
    /// loops its players could run. A game whose decklists hold no shortcut's pieces yields none.
    pub fn shortcuts(&self) -> impl Iterator<Item = &'static vellum_card::ShortcutDef> + '_ {
        (self.cards.shortcuts().iter().copied()).filter(|shortcut| {
            (shortcut.pieces.iter()).all(|&(card, _)| self.defs.iter().any(|d| d.name == card))
        })
    }

    /// Allows a scenario to start with player counters even when its cards never use them.
    pub fn enable_starting_player_counters(&mut self) {
        self.capabilities |= Capability::PlayerCounters.bit();
    }

    /// Whether the cards or the starting position need `capability`.
    #[inline]
    pub fn can(&self, capability: Capability) -> bool {
        self.capabilities.contains(capability)
    }

    /// Whether a card of the game has `one` or `other`: a test of the word of each. Compiled into
    /// each caller, where both are constants.
    #[expect(
        clippy::inline_always,
        reason = "a call builds and compares whole sets"
    )]
    #[inline(always)]
    pub fn can_either(&self, one: Capability, other: Capability) -> bool {
        self.can(one) || self.can(other)
    }

    #[inline]
    pub fn cards(&self) -> &'static CardTable {
        self.cards
    }

    /// Whether `card` is a token created with abilities of "the exiled cards"
    /// ([`CardDef::lends_exiled_with`]), which are then among its copiable values. A card that has
    /// the abilities of the cards it exiles itself is none: a copy of it has exiled nothing.
    #[cold]
    #[inline(never)]
    pub fn is_handed_exiled(&self, card: impl CardId) -> bool {
        let def = self.def(card);
        def.lends_exiled_with()
            && (self.defs.iter())
                .any(|maker| maker.tokens.iter().any(|&token| std::ptr::eq(token, def)))
    }

    /// The definition behind a game index.
    #[inline]
    pub fn def(&self, card: impl CardId) -> &'static CardDef {
        self.defs[card.index()]
    }

    /// Hashes what the table was built from, which decides the rest of it. The definitions are
    /// hashed by address, so the hash means nothing in another process.
    pub fn hash_sources<H: std::hash::Hasher>(&self, h: &mut H) {
        use std::hash::Hash;
        self.format.hash(h);
        std::ptr::from_ref(self.cards).hash(h);
        for &def in &self.defs {
            std::ptr::from_ref(def).hash(h);
        }
        (&self.decks, &self.sideboards, &self.commanders).hash(h);
        (self.batches, self.for_ante()).hash(h);
    }

    /// How many distinct cards the game has.
    #[inline]
    pub fn len(&self) -> usize {
        self.defs.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    /// Every game index, in order: the cards of the first deck by first appearance, then
    /// the second's, then their tokens and emblems.
    pub fn indices<C: CardId>(&self) -> impl ExactSizeIterator<Item = C> + use<C> {
        (0..self.defs.len()).map(C::from_index)
    }
}
