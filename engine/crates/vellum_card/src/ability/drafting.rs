//! Abilities that work only while cards are drafted ([CR 905.1a], [CR 905.2c]) or between the
//! draft and the game. Vellum holds no draft of physical packs with these abilities, so none of
//! them does anything during a game, but a definition states every one.
//!
//! [CR 905.1a]: https://yawgatog.com/resources/magic-rules/#R9051a
//! [CR 905.2c]: https://yawgatog.com/resources/magic-rules/#R9052c

use super::{Ability, AbilityKind, OfKind};
use crate::ids::ZoneSet;
use crate::{Colors, Subtype};

/// What a printed line about drafting says, one variant for each text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drafting {
    /// "Draft this card face up."
    FaceUp,
    /// "Instead of drafting a card from a booster pack, you may draft each card in that booster
    /// pack, one at a time. If you do, turn this card face down and you can't draft cards for
    /// the rest of this draft round."
    InsteadDraftWholePack,
    /// "As you draft a card, you may draft an additional card from that booster pack. If you
    /// do, put this card into that booster pack."
    ExtraPick,
    /// "Reveal this card as you draft it. The player to your right chooses a color, you choose
    /// another color, then the player to your left chooses a third color." The colors are read
    /// by [`crate::Filter::ColorNotedInDraft`].
    RevealAndChooseColors,
    /// "Reveal this card as you draft it. Reveal the next card you draft and note its name."
    /// The names are read by [`crate::Filter::NameNotedInDraft`].
    RevealAndNoteNextName,
    /// "Each player passes the last card from each booster pack to a player who drafted a card
    /// named [this card]."
    ReceiveLastCards,
    /// "As you draft a card, you may remove it from the draft face down. (Those cards aren't in
    /// your card pool.)" The cards removed are counted by [`crate::Amount::RemovedFromDraft`].
    RemoveDrafted,
    /// "Reveal this card as you draft it. You may look at the next card drafted from this
    /// booster pack."
    RevealAndLookAtNext,
    /// "Reveal this card as you draft it and note the player who passed it to you." The players
    /// are read by [`crate::Players::NotedInDraft`].
    RevealAndNotePasser,
    /// "Immediately after the draft, you may reveal a card in your card pool. Each other player
    /// may offer you one card in their card pool in exchange. You may accept any one offer."
    ExchangeAfterDraft,
    /// "Reveal this card as you draft it. After you draft this card, you may add a booster pack
    /// to the draft. (Your next pick is from that booster pack. Pass it to the next player and
    /// it's drafted this draft round.)"
    AddBoosterPack,
    /// "Reveal this card as you draft it and note how many cards you've drafted this draft
    /// round, including this card." The numbers are read by
    /// [`crate::Amount::HighestNotedInDraft`].
    RevealAndNotePickNumber,
    /// "During the draft, you may turn this card face down. If you do, look at any unopened
    /// booster pack in the draft or any booster pack not being looked at by another player."
    TurnDownToLookAtPack,
    /// "As long as this card is face up during the draft, you can't look at booster packs and
    /// must draft cards at random. After you draft three cards this way, turn this card face
    /// down. (You may look at cards as you draft them.)"
    DraftAtRandom,
    /// "During the draft, you may turn this card face down. If you do, look at the next card
    /// drafted by a player of your choice."
    TurnDownToLookAtNext,
    /// "As you draft a card, you may draft an additional card from that booster pack. If you
    /// do, turn this card face down, then pass the next booster pack without drafting a card
    /// from it. (You may look at that booster pack.)"
    ExtraPickThenSkipPack,
    /// "As you draft a card, you may remove it from the draft face up. (It isn't in your card
    /// pool.)" The keywords of the creature cards removed are lent by
    /// [`crate::LentFrom::RemovedFromDraft`].
    RemoveDraftedFaceUp,
    /// "As you draft a creature card, you may reveal it, note its name, then turn this card face
    /// down." The names are read by [`crate::Filter::NameNotedInDraft`].
    NoteCreatureName,
    /// "As you draft a creature card, you may reveal it, note its creature types, then turn this
    /// card face down." The types are read by [`crate::Filter::CreatureTypeNotedInDraft`].
    NoteCreatureTypes,
    /// "As you draft a card, you may reveal it, note its name, then turn this card face down."
    /// The names are read by [`crate::Filter::NameNotedInDraft`].
    NoteCardName,
    /// "Reveal this card as you draft it. The next time a player drafts a card from this booster
    /// pack, guess that card's name. Then that player reveals the drafted card." Whether a guess
    /// was right is read by [`crate::Condition::GuessedInDraft`].
    RevealAndGuessNext,
    /// "Before you shuffle your deck to start the game, you may reveal this card from your deck and
    /// exile [a card with one of these types] you drafted that isn't in your deck." With `or_more`
    /// it says "`least` or more" such cards, and otherwise exactly `least`. It is no line of the
    /// draft itself: a game asks about it before the opening hands are drawn, of a player with notes
    /// of a draft ([`DraftNotes`]), who drafted. The cards exiled are read by
    /// [`crate::Filter::ExiledWithCardsNamed`]. Arcane Savant and Volatile Chimera.
    ExileBeforeShuffle {
        cards: crate::Types,
        least: u8,
        or_more: bool,
    },
}

/// What a player noted as they drafted cards with one name, which a scenario supplies and a
/// game reads ([CR 905.2c]). Notes are each card name's own, so a player has one record for each
/// name, and an ability reads the record of the name it gives, as its text does: "cards named
/// Garbage Fire". Empty unless a setup says otherwise, since Vellum holds no draft that notes it.
///
/// [CR 905.2c]: https://yawgatog.com/resources/magic-rules/#R9052c
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DraftNotes {
    /// The name of the drafted cards that these notes are for.
    pub card: &'static str,
    /// The names noted for the cards that note names, as Aether Searcher does.
    pub names: &'static [&'static str],
    /// How many cards were removed from the draft, as Cogwork Grinder does.
    pub removed: u16,
    /// The highest number noted, as for Lurking Automaton.
    pub highest: u16,
    /// The players noted, as Cogwork Tracker does, one bit for each seat.
    pub players: u8,
    /// The colors chosen, as for Paliano, the High City and Regicide.
    pub colors: Colors,
    /// The creature types noted, as Paliano Vanguard does.
    pub creature_types: &'static [Subtype],
    /// The names of the cards removed from the draft face up, as Animus of Predation does, whose
    /// creature cards lend the keywords printed on them.
    pub removed_face_up: &'static [&'static str],
    /// Whether a guess about the next card drafted was right, as for Spire Phantasm.
    pub guessed: bool,
    /// The names of the cards this player exiled before the game with these cards, for a scenario
    /// that starts after that ([`Drafting::ExileBeforeShuffle`]). A game that asks its players
    /// leaves this empty.
    pub exiled: &'static [&'static str],
}

impl DraftNotes {
    /// Nothing noted.
    pub const NONE: DraftNotes = DraftNotes {
        card: "",
        names: &[],
        removed: 0,
        highest: 0,
        players: 0,
        colors: Colors::NONE,
        creature_types: &[],
        removed_face_up: &[],
        guessed: false,
        exiled: &[],
    };
}

impl Ability {
    /// A line that works only during a draft. It works in no zone, so it is inert in a game,
    /// and stays one of the printed abilities that copies and ability loss read.
    pub const fn drafting(drafting: &'static Drafting) -> Ability {
        Ability {
            of_kind: OfKind::Drafting(drafting),
            zones: ZoneSet::NONE,
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// The cards this line has its player exile before the game: their types, the fewest, and
    /// whether there may be more ([`Drafting::ExileBeforeShuffle`]).
    pub const fn exiles_before_shuffle(&self) -> Option<(crate::Types, u8, bool)> {
        if let Some(&Drafting::ExileBeforeShuffle {
            cards,
            least,
            or_more,
        }) = self.drafting_line()
        {
            Some((cards, least, or_more))
        } else {
            None
        }
    }

    /// The line of an ability that works only during a draft ([`Ability::drafting`]).
    pub const fn drafting_line(&self) -> Option<&'static Drafting> {
        if let OfKind::Drafting(drafting) = self.of_kind {
            Some(drafting)
        } else {
            None
        }
    }
}
