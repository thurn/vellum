//! What the rules about activating equip abilities say ([`EquipRule`]).

use crate::EquipRule;

/// "You may activate equip abilities any time you could cast an instant" or "you may pay {0}
/// rather than pay the equip cost of the first equip ability you activate during each of your
/// turns" or "each turn", with `who` for "you".
pub(super) fn says(rule: EquipRule, who: &str) -> String {
    match rule {
        EquipRule::Timing => {
            format!("{who} may activate equip abilities any time {who} could cast an instant")
        }
        EquipRule::FirstIsFree => format!(
            "{who} may pay {{0}} rather than pay the equip cost of the first equip ability {who} \
             activate during each of your turns"
        ),
        EquipRule::FirstEachTurnIsFree => format!(
            "{who} may pay {{0}} rather than pay the equip cost of the first equip ability {who} \
             activate each turn"
        ),
    }
}
