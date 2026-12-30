//! Mana in an object's colors that an effect adds ([`ManaInColorsOf`]), and mana in any
//! combination of some colors that is kept as steps and phases end ([`KeptManaInColors`]).
//!
//! Who chooses the color of mana "of any one color" that an effect adds, and what that mana may
//! be spent on ([`OneColorTerms`]).

use crate::ManaGain;
use crate::characteristics::Colors;
use crate::continuous::Duration;
use crate::effect::{Amount, Objects, Players};
use crate::mana::ManaRestriction;

/// The terms of [`crate::ManaGain::OfOneColor`] beside its players and its amount.
#[derive(Clone, Copy, Debug)]
pub struct OneColorTerms {
    pub chooser: ColorChooser,
    /// The colors the choice is among: "add {U}, {R}, or {W}" (Narset of the Ancient Way), or all
    /// five for "any one color". Never none.
    pub colors: Colors,
    /// "Spend this mana only to activate abilities." (Boommobile), if the mana is restricted
    /// ([CR 106.6]): "Some spells or abilities that produce mana restrict how that mana can be
    /// spent".
    ///
    /// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
    pub spent_only: Option<&'static ManaRestriction>,
    /// "Until end of turn, you don't lose this mana as steps and phases end." (Branch of
    /// Vitu-Ghazi), if the mana is kept: until the end of combat or of the turn. Other mana goes
    /// with the step or phase ([CR 106.4]): "Each player's mana pool empties at the end of each
    /// step and phase". Mana that is kept is never also restricted.
    ///
    /// [CR 106.4]: https://yawgatog.com/resources/magic-rules/#R1064
    pub kept: Option<Duration>,
}

/// "Add [first] mana of any one color and [second] mana of any other color"
/// ([`crate::ManaGain::TwoColors`]): two colors, never the same one, chosen as the effect
/// is applied (see CR 608.2d). Open the Omenpaths.
#[derive(Clone, Copy, Debug)]
pub struct TwoColorMana {
    pub player: Players,
    /// How much mana of the first color chosen.
    pub first: u8,
    /// How much mana of the other color.
    pub second: u8,
    /// What all of it may be spent on, if restricted (see CR 106.6).
    pub spent_only: Option<&'static ManaRestriction>,
}

/// Who chooses the color, as the effect is applied (see CR 608.2d).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorChooser {
    /// Each player who adds the mana chooses for themselves: "add four mana of any one color",
    /// "target player adds one mana of any color".
    Recipient,
    /// The controller of the spell or ability chooses once, for every player who adds the mana:
    /// "Choose a color. Target player adds three mana of the chosen color" (Radiant Lotus).
    You,
}

impl crate::Effect {
    /// What the mana this instruction itself adds may be spent on, if it is restricted
    /// ([`OneColorTerms::spent_only`]).
    pub const fn restricted_mana(&self) -> Option<&'static ManaRestriction> {
        if let crate::Effect::Mana(ManaGain::OfOneColor { terms, .. }) = self {
            terms.spent_only
        } else if let crate::Effect::Mana(ManaGain::TwoColors(mana)) = self {
            mana.spent_only
        } else if let crate::Effect::Mana(ManaGain::OfKind { spent_only, .. }) = self {
            *spent_only
        } else if let crate::Effect::Mana(ManaGain::KeptRestricted { spent_only, .. }) = self {
            Some(spent_only)
        } else if let crate::Effect::Mana(
            ManaGain::RestrictedCombination { restriction, .. }
            | ManaGain::KeptRestrictedCombination { restriction, .. },
        ) = self
        {
            Some(restriction)
        } else {
            None
        }
    }
}

impl crate::Ability {
    /// Visits what the mana that this ability's instructions add may be spent on, for each that
    /// is restricted. The restriction of a mana ability itself is [`crate::Ability::spend`].
    pub fn restricted_mana(&self, visit: &mut dyn FnMut(&'static ManaRestriction)) {
        let visit = std::cell::RefCell::new(visit);
        let find = |effect: &crate::Effect| {
            effect.any(&|instruction| {
                if let Some(restriction) = instruction.restricted_mana() {
                    visit.borrow_mut()(restriction);
                }
                false
            });
        };
        if let crate::Behavior::Data(effect) = self.body() {
            find(effect);
        }
        if let Some(modal) = self.modes() {
            modal.shared.into_iter().for_each(find);
            modal.modes.iter().for_each(|mode| find(mode.effect));
        }
    }
}

impl OneColorTerms {
    /// Mana its own player chooses the color of and may spend on anything.
    pub const PLAIN: OneColorTerms = OneColorTerms {
        chooser: ColorChooser::Recipient,
        colors: Colors::ALL,
        spent_only: None,
        kept: None,
    };

    /// These terms with the color chosen among `colors` alone: "add {U}, {R}, or {W}".
    #[must_use]
    pub const fn among(self, colors: Colors) -> OneColorTerms {
        OneColorTerms { colors, ..self }
    }

    /// These terms with mana that may be spent only as `restriction` says.
    #[must_use]
    pub const fn spent_only_on(self, restriction: &'static ManaRestriction) -> OneColorTerms {
        OneColorTerms {
            spent_only: Some(restriction),
            ..self
        }
    }
}

/// "[Player] adds [count] mana in any combination of its colors"
/// ([`crate::ManaGain::InAnyCombinationOf`]): the player chooses the color of each mana as
/// the effect is applied (see CR 608.2d), among the colors that `colors_of` has, or had as an
/// earlier instruction moved it. An object with no color adds no mana ([CR 106.5]): "If an ability
/// would produce one or more mana of an undefined type, it produces no mana instead." Omnath,
/// Locus of All.
///
/// [CR 106.5]: https://yawgatog.com/resources/magic-rules/#R1065
#[derive(Clone, Copy, Debug)]
pub struct ManaInColorsOf {
    pub player: Players,
    pub colors_of: Objects,
    pub count: Amount,
}

/// "[Player] adds [amount] mana in any combination of [colors]. Until [end of turn or of combat],
/// you don't lose this mana as steps and phases end" ([`crate::ManaGain::KeptInColors`]): the
/// player chooses the color of each mana as the effect is applied (see CR 608.2d), and only that
/// mana outlasts the steps and phases. Other mana in the pool, even of the same color, still goes
/// ([CR 106.4]): "Each player's mana pool empties at the end of each step and phase". Grand Warlord
/// Radha.
///
/// [CR 106.4]: https://yawgatog.com/resources/magic-rules/#R1064
#[derive(Clone, Copy, Debug)]
pub struct KeptManaInColors {
    pub player: Players,
    pub amount: Amount,
    /// The colors each mana is chosen among: two or more.
    pub colors: Colors,
    /// [`Duration::EndOfTurn`] or [`Duration::EndOfCombat`].
    pub until: Duration,
}
