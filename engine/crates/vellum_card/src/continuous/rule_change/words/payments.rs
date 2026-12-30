//! The words of the rules about spending mana, equip costs and the size of a hand.

use super::super::spell_words::spells;
use super::super::{EquipRule, Governed, HandSize};

/// A change to equip abilities.
pub(super) fn equip_words(rule: EquipRule) -> String {
    match rule {
        EquipRule::Timing => "activating equip abilities at instant speed".to_owned(),
        EquipRule::FirstIsFree => {
            "paying {0} for the first equip ability of each of their turns".to_owned()
        }
        EquipRule::FirstEachTurnIsFree => {
            "paying {0} for the first equip ability of each turn".to_owned()
        }
    }
}

/// A change to the maximum hand size.
pub(super) fn hand_size_words(size: HandSize) -> String {
    match size {
        HandSize::Set(n) => {
            format!("with a maximum hand size of {n}")
        }
        HandSize::Plus(n) => {
            format!("with a maximum hand size adjusted by {n:+}")
        }
        HandSize::SetTo(_) => "with a maximum hand size equal to a count".to_owned(),
        HandSize::SevenMinus(_) => "with a maximum hand size of seven minus a count".to_owned(),
    }
}

/// A permission to spend mana as though it were other mana.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "`words` sends only these here"
)]
pub(super) fn spending_words(what: Governed) -> String {
    match what {
        Governed::SpendAnyTypeToCast(filter) => {
            format!("spending mana of any type to cast {}", spells(filter))
        }
        Governed::SpendAsAnyColorToCast(filter) => format!(
            "spending mana as though it were mana of any color to cast {}",
            spells(filter)
        ),
        Governed::SpendAnyTypeForOneSpell => {
            "spending mana of any type on the mana cost of one spell".to_owned()
        }
        Governed::SpendAsAnyColorForAnything => {
            "spending mana as though it were mana of any color".to_owned()
        }
        Governed::SpendOnlyAs { color } => format!(
            "spending {color:?} mana as though it were mana of any color, and other mana only as \
             though it were colorless mana"
        ),
        Governed::SpendColorAsColor { from, to } => {
            format!("spending {from:?} mana as though it were {to:?} mana")
        }
        Governed::SpendAsAnyColor(_) => {
            "spending mana as though it were mana of any color to activate some abilities"
                .to_owned()
        }
        Governed::SpendAnyTypeToActivate(_) => {
            "spending mana of any type to activate some abilities".to_owned()
        }
        Governed::SpendColorAsAnyColor(color, _) => format!(
            "spending {color:?} mana as though it were mana of any color to activate some \
                 abilities"
        ),
        _ => unreachable!("asked only of a rule about spending mana"),
    }
}
