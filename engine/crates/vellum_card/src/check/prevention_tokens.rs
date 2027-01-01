//! Prevention riders that create tokens for each 1 damage prevented.

use crate::DamageInstruction;
use crate::ability::Behavior;
use crate::continuous::{Replaced, Replacement, Rewrite};
use crate::definition::Face;
use crate::effect::{Amount, Effect, Players, PreventSide, Prevention, Recipients};

/// Whether `effect` is a prevent-all shield on you with a `then` rider that creates tokens for
/// each 1 damage prevented.
pub(crate) const fn all_to_you_creates_tokens(face: &Face, effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Damage(DamageInstruction::PreventDamage {
            to: Recipients::Players(Players::You),
            prevention: Prevention::All,
            side: PreventSide::To,
            from: None,
            then: Some(then),
            ..
        }) if then.index() < face.abilities.len()
            && creates_prevented_tokens(&face.abilities[then.index()])
    )
}

/// Whether `ability` is "for each 1 damage prevented this way, create a [token]"
/// (`Ability::replacing(&Replacement::IF_PREVENTED).effect(&create_tokens_arriving(you(), token, Amount::Carried, Arrival::NONE))`).
pub(crate) const fn creates_prevented_tokens(ability: &crate::Ability) -> bool {
    matches!(
        ability.replacement(),
        Some(Replacement {
            replaces: Replaced::None,
            rewrite: Rewrite::Also,
        })
    ) && matches!(
        ability.body(),
        Behavior::Data(Effect::CreateTokens {
            player: Players::You,
            count: Amount::Carried,
            arrival,
            ..
        }) if !arrival.tapped
            && arrival.attacking.is_none()
            && arrival.counters.is_empty()
            && arrival.attached_to.is_none()
    )
}
