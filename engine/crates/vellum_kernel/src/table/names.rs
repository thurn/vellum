//! The catalog of card names a player can choose in this game.
//!
//! Implements: CR 201.4

use vellum_card::definition::Shape;
use vellum_card::{
    CardDef, FACE_DOWN_ARTIFACT_5_5_CARD, FACE_DOWN_COPY, FACE_DOWN_WARD_CARD, Face, FaceIx,
};

use super::GameTable;

/// The catalog numbers and additional face names for the cards in `defs` ([`GameTable::names`]).
/// The catalog skips tokens, emblems, [`FACE_DOWN_COPY`], [`FACE_DOWN_WARD_CARD`] and
/// [`FACE_DOWN_ARTIFACT_5_5_CARD`]. A split card contributes each
/// half's name (see [CR 709.4a], "Each split card has two names.").
///
/// [CR 201.4c] says "If a player wants to choose a flip card’s alternative name, the player
/// may do so." [CR 201.4f] also allows "the alternative name of an adventurer card, omen card,
/// or preparation card".
///
/// [CR 201.4d] says "If a player wants to choose the name of the back face of a double-faced
/// card, the player may do so."
///
/// [CR 201.4c]: https://yawgatog.com/resources/magic-rules/#R2014c
/// [CR 201.4d]: https://yawgatog.com/resources/magic-rules/#R2014d
/// [CR 201.4f]: https://yawgatog.com/resources/magic-rules/#R2014f
/// [CR 709.4a]: https://yawgatog.com/resources/magic-rules/#R7094a
pub(super) fn card_names(defs: &[&'static CardDef]) -> (Vec<usize>, Vec<&'static str>) {
    let is_card = |def: &CardDef| {
        !std::ptr::eq(def, &raw const FACE_DOWN_COPY)
            && !std::ptr::eq(def, &raw const FACE_DOWN_WARD_CARD)
            && !std::ptr::eq(def, &raw const FACE_DOWN_ARTIFACT_5_5_CARD)
            && !defs
                .iter()
                .any(|d| d.tokens.iter().any(|&token| std::ptr::eq(token, def)))
    };
    let mut names: Vec<usize> = Vec::new();
    let mut alternative_names = Vec::new();
    for (i, &def) in defs.iter().enumerate() {
        if is_card(def)
            && !names
                .iter()
                .any(|&n| defs[n].face_name(FaceIx::FRONT) == def.face_name(FaceIx::FRONT))
        {
            names.push(i);
            if matches!(def.shape, Shape::Adventure | Shape::Omen | Shape::Flip) {
                alternative_names.push(def);
            }
        }
    }
    // Keep existing split and preparation choices at their catalog numbers.
    let split_and_prepared_cards = names
        .iter()
        .map(|&i| defs[i])
        .filter(|def| def.shape.is_split() || matches!(def.shape, Shape::Prepared));
    let double_faced_cards = defs
        .iter()
        .copied()
        .filter(|def| def.shape.is_double_faced() && is_card(def));
    let mut additional_face_names = Vec::new();
    for def in split_and_prepared_cards
        .chain(double_faced_cards)
        .chain(alternative_names)
    {
        let name = def.face_name(FaceIx::BACK);
        if !name.is_empty()
            && !additional_face_names.contains(&name)
            && !names
                .iter()
                .any(|&n| defs[n].face_name(FaceIx::FRONT) == name)
        {
            additional_face_names.push(name);
        }
    }
    names.extend(defs.len()..defs.len() + additional_face_names.len());
    (names, additional_face_names)
}

impl GameTable {
    /// The game index of each card name of the game a player may choose, in game order
    /// ([CR 201.4](https://yawgatog.com/resources/magic-rules/#R2014)): "the player must
    /// choose the name of a card in the Oracle card reference". A token's name is among them
    /// only where a card has it: tokens and emblems are not cards in that reference. Every
    /// other name has the same consequences in this game, as no card of it has that name, so
    /// one choice ("another card") stands for them all. A permanent that has the names of all
    /// cards of a kind ([`vellum_card::Modification::AllNames`]) has some of those names, and that
    /// choice says of none of them: a player who means that permanent chooses its own name.
    #[inline]
    pub fn names(&self) -> &[usize] {
        &self.names
    }

    /// The number an effect keeps for `name` ([`GameTable::name_kept_as`]), which is never 0, or
    /// `None` for a name no card of the game has, as most tokens' are.
    pub fn number_to_keep(&self, name: &str) -> Option<u32> {
        let number = (self.names.iter()).find(|&&n| self.chosen_name(n) == Some(name))?;
        u32::try_from(*number).ok()?.checked_add(1)
    }

    /// Keep a permanent's public name for display after it leaves. This includes token
    /// names, even those a player cannot choose (see CR 201.4, quoted on [`Self::names`]).
    /// A face-down permanent has no name to keep.
    pub fn permanent_name_to_keep(&self, name: &str) -> Option<u32> {
        if name.is_empty() {
            return None;
        }
        let mut numbers = 0..self.defs.len() + self.additional_face_names.len();
        let number = numbers.find(|&n| self.chosen_name(n) == Some(name))?;
        u32::try_from(number).ok()?.checked_add(1)
    }

    /// A name kept by [`Self::number_to_keep`] or [`Self::permanent_name_to_keep`].
    pub fn name_kept_as(&self, kept: u32) -> Option<&'static str> {
        self.chosen_name(usize::try_from(kept.checked_sub(1)?).ok()?)
    }

    /// A card name by its catalog number ([`GameTable::names`]).
    pub(crate) fn chosen_name(&self, number: usize) -> Option<&'static str> {
        if let Some(def) = self.defs.get(number) {
            Some(def.face_name(FaceIx::FRONT))
        } else {
            self.additional_face_names
                .get(number - self.defs.len())
                .copied()
        }
    }

    /// The printed face whose name is catalog number `number` ([`GameTable::names`]): a
    /// card's front face, or the second face or half of a card whose other name it is, as a
    /// filter of the names offered reads it ("a nonland card name").
    pub fn chosen_face(&self, number: usize) -> Option<&'static Face> {
        if let Some(def) = self.defs.get(number) {
            return Some(def.face(FaceIx::FRONT));
        }
        let name = self.chosen_name(number)?;
        (self.defs.iter())
            .find(|def| def.faces.len() > 1 && def.face_name(FaceIx::BACK) == name)
            .map(|def| def.face(FaceIx::BACK))
    }
}
