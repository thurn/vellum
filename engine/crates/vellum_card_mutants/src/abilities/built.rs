//! Neighbours that a builder of the vocabulary makes: another activation limit, and another product
//! of a mana ability whose mana goes to a chosen player.

use vellum_card::ManaGain;
use vellum_card::{Ability, AbilityKind, Amount, Cost, Effect, ManaSet, Players};

use crate::{Kind, leak, leak_slice};

/// "Only once each turn" for an ability that triggers twice, or is activated two or three times.
pub(super) fn limit_neighbour(
    ability: &Ability,
    add: &mut impl FnMut(&'static str, Kind, String, Ability),
) {
    if matches!(
        ability.limit(),
        vellum_card::Limit::TwiceEachTurn
            | vellum_card::Limit::ThriceEachTurn
            | vellum_card::Limit::EachTurnUpToAmount
    ) {
        let once = ability.once_instead_of_several();
        let kind = if ability.kind() == AbilityKind::Triggered {
            Kind::TriggerCondition
        } else {
            Kind::AbilityCondition
        };
        add("limit", kind, "once each turn".to_owned(), once);
    }
}

/// "Choose a player. That player adds [product]." ([`Ability::mana_for_chosen_player`]), of the
/// first kind of mana that `product` has.
pub(super) fn for_chosen_player(cost: Cost, product: ManaSet) -> Ability {
    let kind = (vellum_card::ManaColor::ALL.into_iter())
        .find(|&kind| product.includes(kind))
        .expect("a product has a kind of mana");
    let body = leak(Effect::Sequence(leak_slice(vec![
        vellum_card::effect::build::choose_value(Players::You, vellum_card::ChosenKind::Player),
        Effect::Mana(ManaGain::OfKind {
            player: Players::Chosen,
            kind,
            amount: Amount::Fixed(product.amount),
            spent_only: None,
        }),
    ])));
    let one = ManaSet {
        colors: ManaSet::one(kind).colors,
        ..product
    };
    Ability::mana_for_chosen_player(cost, one, body)
}
