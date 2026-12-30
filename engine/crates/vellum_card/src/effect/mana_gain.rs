//! Instructions for [`crate::Effect::Mana`].

use crate::{Amount, ManaColor, ManaSet, Players};

/// Mana a spell or ability adds to a player’s mana pool.
#[derive(Clone, Copy, Debug)]
pub enum ManaGain {
    /// "[Player] adds [mana]" (see CR 106.3): of a set of several kinds, the player chooses one.
    Choice { player: Players, mana: ManaSet },
    /// "[Player] adds [amount] mana of [kind]", by a spell or an ability that is no mana ability,
    /// as "add an amount of {C} equal to that spell's mana value" (see CR 106.4). No one chooses
    /// the kind. `spent_only` is what the mana may be spent on, if it is restricted (see CR 106.6).
    OfKind {
        player: Players,
        kind: ManaColor,
        amount: Amount,
        spent_only: Option<&'static crate::ManaRestriction>,
    },
    /// "[Player] adds [the mana ability's product]": the effect of a mana ability whose product is
    /// more than one fixed amount of one kind or one color ([`crate::Ability::mana_of`]), as "Add
    /// {B} for each Swamp you control." (see CR 106.3). [`crate::Ability::product`] has the terms.
    Product { player: Players },
    /// "[Player] adds [amount] mana in any combination of [colors]" (see CR 608.2d).
    InAnyCombination {
        player: Players,
        amount: Amount,
        colors: crate::Colors,
    },
    /// The same, in any combination of the colors of an object ([`super::ManaInColorsOf`]).
    InAnyCombinationOf(super::ManaInColorsOf),
    /// The same, among some colors, of mana that is kept ([`super::KeptManaInColors`]).
    KeptInColors(super::KeptManaInColors),
    /// Each mana's color is chosen on resolution; each unit is restricted (see CR 106.6).
    RestrictedCombination {
        player: Players,
        amount: Amount,
        restriction: &'static crate::ManaRestriction,
    },
    /// `RestrictedCombination` of mana that its player keeps as steps and phases end, until the
    /// turn does (see CR 106.4, CR 514.2), the one time that restricted mana can be kept to.
    KeptRestrictedCombination {
        player: Players,
        amount: Amount,
        restriction: &'static crate::ManaRestriction,
    },
    /// Adds [amount] mana of one color chosen on resolution (CR 608.2d), on [`super::OneColorTerms`].
    OfOneColor {
        player: Players,
        amount: Amount,
        terms: super::OneColorTerms,
    },
    /// Mana of two different colors chosen on resolution ([`super::TwoColorMana`]).
    TwoColors(&'static super::TwoColorMana),
    /// "Add [mana]. Until [turn or combat ends], you keep this mana" (see CR 106.4, CR 514.2).
    Kept {
        player: Players,
        color: ManaColor,
        amount: Amount,
        until: crate::Duration,
    },
    /// `Kept` of mana that may be spent only as `spent_only` says (see CR 106.6).
    KeptRestricted {
        player: Players,
        color: ManaColor,
        amount: Amount,
        until: crate::Duration,
        spent_only: &'static crate::ManaRestriction,
    },
}
