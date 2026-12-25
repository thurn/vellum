//! Mana in an object's colors that an effect adds ([`ManaInColorsOf`]).
//!
//! Who chooses the color of mana "of any one color" that an effect adds, and what that mana may
//! be spent on ([`OneColorTerms`]).

use crate::continuous::Duration;
use crate::effect::{Amount, Objects, Players};
use crate::mana::ManaRestriction;

/// The terms of [`crate::Effect::AddManaOfOneColor`] beside its players and its amount.
#[derive(Clone, Copy, Debug)]
pub struct OneColorTerms {
    pub chooser: ColorChooser,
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
        if let crate::Effect::AddManaOfOneColor { terms, .. } = self {
            terms.spent_only
        } else if let crate::Effect::AddManaOfKind { spent_only, .. } = self {
            *spent_only
        } else if let crate::Effect::AddManaKeptRestricted { spent_only, .. } = self {
            Some(spent_only)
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
        spent_only: None,
        kept: None,
    };
}

/// "[Player] adds [count] mana in any combination of its colors"
/// ([`crate::Effect::AddManaInAnyCombinationOf`]): the player chooses the color of each mana as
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
