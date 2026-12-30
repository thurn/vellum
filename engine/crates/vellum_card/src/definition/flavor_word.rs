//! Where a card prints a flavor word or an ability word, and how it words an instruction that
//! replaces an earlier one. Only the card's text reads any of this.

use crate::index::AbilityIx;

/// A flavor word or ability word and where one of the face's abilities prints it
/// ([`Face::flavor_words`](crate::Face::flavor_words)).
///
/// An ability word is recorded only for the text ([CR 207.2c]): "An ability word appears in
/// italics at the beginning of some abilities. Ability words are similar to keywords in that
/// they tie together cards that have similar functionality, but they have no special rules
/// meaning and no individual entries in the Comprehensive Rules."
///
/// [CR 207.2c]: https://yawgatog.com/resources/magic-rules/#R2072c
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlavorWord {
    pub ability: AbilityIx,
    /// The word without its dash, or "" where the ability has only a [`WordPlace::Instead`]
    /// sentence with no word before it.
    pub word: &'static str,
    pub place: WordPlace,
}

/// Which paragraph of an ability a [`FlavorWord`] begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordPlace {
    /// The ability itself.
    Opening,
    /// The ability's last sentence, which adds to the sentences before it: Arrester's Zeal's
    /// "Addendum — If you cast this spell during your main phase, that creature gains flying
    /// until end of turn."
    Last,
    /// The sentence that replaces the one before it. The ability has one [`Effect::If`] with
    /// both branches, and the text says the `otherwise` branch first, then the `then` branch
    /// with "instead".
    ///
    /// [`Effect::If`]: crate::Effect::If
    Instead {
        /// Whether the condition comes last, as in Tragic Slip's "Morbid — That creature gets
        /// -13/-13 until end of turn instead if a creature died this turn.", and not first, as
        /// in Mysteries of the Deep's "Landfall — If you had a land enter the battlefield under
        /// your control this turn, draw three cards instead."
        condition_last: bool,
    },
    /// The paragraph of one of the face's casting options ([`Face::casting`](crate::Face::casting)),
    /// which [`FlavorWord::ability`] counts instead of its abilities: "Frenzied Metabolism — As an
    /// additional cost to cast this spell, ...".
    Cost,
}

impl FlavorWord {
    const fn at(ability: u8, word: &'static str, place: WordPlace) -> FlavorWord {
        FlavorWord {
            ability: AbilityIx::new(ability),
            word,
            place,
        }
    }

    /// "[word] —" before the `ability`th of the face's abilities, counting from 0.
    pub const fn new(ability: u8, word: &'static str) -> FlavorWord {
        FlavorWord::at(ability, word, WordPlace::Opening)
    }

    /// "[word] —" before the last sentence of the `ability`th of the face's abilities
    /// ([`WordPlace::Last`]).
    pub const fn last(ability: u8, word: &'static str) -> FlavorWord {
        FlavorWord::at(ability, word, WordPlace::Last)
    }

    /// "[word] —" before the paragraph of the `option`th of the face's casting options, counting
    /// from 0 ([`WordPlace::Cost`]).
    pub const fn of_cost(option: u8, word: &'static str) -> FlavorWord {
        FlavorWord::at(option, word, WordPlace::Cost)
    }

    /// "[Instruction]. [word] — If [condition], [alternative] instead." of the `ability`th of
    /// the face's abilities. An empty `word` prints none and starts no paragraph, as in Mine
    /// Worker's "You gain 1 life. If you control creatures named Power Plant Worker and Tower
    /// Worker, you gain 3 life instead."
    pub const fn instead_if(ability: u8, word: &'static str) -> FlavorWord {
        let condition_last = false;
        FlavorWord::at(ability, word, WordPlace::Instead { condition_last })
    }

    /// "[Instruction]. [word] — [Alternative] instead if [condition]." of the `ability`th of
    /// the face's abilities, with `word` as in [`FlavorWord::instead_if`].
    pub const fn instead_last(ability: u8, word: &'static str) -> FlavorWord {
        let condition_last = true;
        FlavorWord::at(ability, word, WordPlace::Instead { condition_last })
    }
}
