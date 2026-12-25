//! The words of a cost that acts on the permanent that granted its ability.

use vellum_card::CostAction;

/// What a part does to the permanent named `granter`, which granted the ability
/// ([`vellum_card::CostPart::Granter`]): "tap Fishing Pole", "sacrifice Deconstruction Hammer".
pub fn granter_paid(action: CostAction, granter: &str) -> String {
    let verb = match action {
        CostAction::Tap => "tap",
        CostAction::Sacrifice => "sacrifice",
        _ => "exile",
    };
    format!("{verb} {granter}")
}
