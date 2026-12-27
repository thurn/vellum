//! What a spell's own ability asks of the game as the spell was cast ([`Condition::AsCast`],
//! [`Amount::AsCast`]): the questions a game's table numbers for each face, and the answers the
//! spell remembers ([`Memo::HeldAsCast`], [`Memo::AmountAsCast`]).
//!
//! Implements: none. Stores the answers for the spell's effect to read as it resolves.

use vellum_card::{AbilityKind, Amount, CardDef, Condition, FaceIx, Governed, Node, Objects};

use crate::fixed::Full;
use crate::ids::CardId as _;
use crate::layout::{Layout, Number as _};
use crate::memos::Memo;
use crate::rule_changes::Unchecked;
use crate::state::State;
use crate::table::{GameTable, TableError};

/// How many such questions one face may ask, a bit of [`Memo::HeldAsCast`] each.
const AS_CAST_QUESTIONS: usize = u8::BITS as usize;

/// What a spell's ability asks "as you cast this spell".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AskedAsCast {
    /// Whether this held ([`Condition::AsCast`]).
    Held(&'static Condition),
    /// How much this was ([`Amount::AsCast`]).
    Amount(&'static Amount),
}

/// A question that is asked of the game as a spell becomes cast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AsCast {
    /// The face whose spells ask it, by the index of the card's definition in the game's table.
    /// `None` where a permanent asks it as it enters, "if you cast it during your main phase":
    /// every spell remembers the answer, since the permanent it becomes may enter as a copy of
    /// the one that asks.
    of: Option<(usize, FaceIx)>,
    question: AskedAsCast,
}

impl AsCast {
    /// Each question an ability of `defs` asks of a spell as it becomes cast: those permanents ask
    /// first, once each, so that they have the same bits for every spell, and then those of each
    /// face, once for each face. No game is played with a face whose spell has to answer more than
    /// it has bits for ([`AS_CAST_QUESTIONS`]).
    pub(crate) fn asked_by(defs: &[&CardDef]) -> Result<Vec<AsCast>, TableError> {
        let mut permanents: Vec<AsCast> = Vec::new();
        let mut spells: Vec<AsCast> = Vec::new();
        for (card, def) in defs.iter().enumerate() {
            for (face, at) in def.faces.iter().zip(0..) {
                for ability in face.abilities {
                    let is_spell_only = ability.kind() == AbilityKind::Spell
                        || ability.rule().is_some_and(|rule| {
                            matches!(rule.what, Governed::Counter(Objects::This))
                        });
                    let of = is_spell_only.then_some((card, FaceIx::of_index(at)));
                    let asked = if of.is_some() {
                        &mut spells
                    } else {
                        &mut permanents
                    };
                    ability.walk(&mut |node| {
                        let question = if let Node::Condition(&Condition::AsCast(asked)) = node {
                            AskedAsCast::Held(asked)
                        } else if let Node::Amount(&Amount::AsCast(asked)) = node {
                            AskedAsCast::Amount(asked)
                        } else {
                            return;
                        };
                        let new = AsCast { of, question };
                        if !asked.contains(&new) {
                            asked.push(new);
                        }
                    });
                }
            }
        }
        spells.retain(|spell| !(permanents.iter()).any(|other| other.question == spell.question));
        let too_many = |card: usize| {
            let faces = (spells.iter()).filter_map(|asked| asked.of.filter(|of| of.0 == card));
            let most = (faces.clone())
                .map(|of| faces.clone().filter(|&other| other == of).count())
                .max();
            permanents.len() + most.unwrap_or(0) > AS_CAST_QUESTIONS
        };
        if let Some(card) = (0..defs.len()).find(|&card| too_many(card)) {
            return Err(TableError::Rule {
                card: defs[card].name,
                unchecked: Unchecked::Rules,
            });
        }
        permanents.append(&mut spells);
        Ok(permanents)
    }
}

impl GameTable {
    /// The questions asked of the game as a spell of `face` of `card` becomes cast, that face's
    /// and those any permanent may ask of its spell, each with its
    /// bit in [`Memo::HeldAsCast`], which also names an amount's [`Memo::AmountAsCast`].
    pub fn asked_as_cast<L: Layout>(
        &self,
        card: L::Card,
        face: FaceIx,
    ) -> impl Iterator<Item = (u8, AskedAsCast)> {
        (self.tallies().as_cast.iter())
            .filter(move |asked| asked.of.is_none_or(|of| of == (card.index(), face)))
            .enumerate()
            .map(|(bit, asked)| (1 << bit, asked.question))
    }
}

impl<L: Layout> State<L> {
    /// Has the spell in `slot`, which has just become cast, remember which of the conditions its
    /// face asks held, as the bits of [`GameTable::asked_as_cast`]. A spell for which none held
    /// remembers nothing.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    pub fn remember_held_as_cast(&mut self, slot: L::Slot, held: u8) -> Result<(), Full> {
        if held == 0 {
            return Ok(());
        }
        self.remember(slot, Memo::HeldAsCast(held))
    }

    /// Whether `condition` held as the spell in `slot`, a spell cast as `face` of `card`, became
    /// cast, or as the spell did that became the permanent in `slot`, whose enters ability on that
    /// face asks it. Never of a copy, which was not cast (see CR 707.10).
    pub fn held_as_cast(
        &self,
        t: &GameTable,
        slot: L::Slot,
        card: L::Card,
        face: FaceIx,
        condition: &Condition,
    ) -> bool {
        let held = self.conditions_held_as_cast(slot);
        held != 0
            && t.asked_as_cast::<L>(card, face).any(|(bit, asked)| {
                held & bit != 0 && matches!(asked, AskedAsCast::Held(c) if c == condition)
            })
    }

    /// Has the spell in `slot`, which has just become cast, remember that the amount its face
    /// asks for with the bit `asked` of [`GameTable::asked_as_cast`] was `amount`. A spell for
    /// which it was 0 remembers nothing.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    pub fn remember_amount_as_cast(
        &mut self,
        slot: L::Slot,
        asked: u8,
        amount: L::Count,
    ) -> Result<(), Full> {
        if amount.is_zero() {
            return Ok(());
        }
        self.remember(slot, Memo::AmountAsCast(asked, amount))
    }

    /// How much `amount` was as the spell in `slot`, a spell cast as `face` of `card`, became
    /// cast: 0 for a copy, which was not cast (see CR 707.10).
    pub fn amount_as_cast(
        &self,
        t: &GameTable,
        slot: L::Slot,
        card: L::Card,
        face: FaceIx,
        amount: &Amount,
    ) -> L::Count {
        t.asked_as_cast::<L>(card, face)
            .find(|&(_, asked)| matches!(asked, AskedAsCast::Amount(a) if a == amount))
            .map_or(L::Count::ZERO, |(bit, _)| self.counted_as_cast(slot, bit))
    }
}
