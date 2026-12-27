//! What the layers read as they read the cards exiled with a permanent or in graveyards.
//!
//! Implements: none. Names the inputs that mark the layers' results stale.

use vellum_card::{Amount, Objects};

use super::super::{greatest_graveyard_power, named_as_exiled};
use super::Inputs;
use crate::query::ExiledCards;

/// The linked exile or graveyard cards `amount` reads, plus inputs that determine the power of
/// those cards, since characteristic-defining abilities work in all zones (see [CR 604.3]).
///
/// [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
pub(super) fn linked_inputs(amount: &Amount) -> Inputs {
    let mut inputs = Inputs::NONE;
    amount.walk(&mut |node| {
        if let vellum_card::Node::Amount(Amount::Power(objects) | Amount::Toughness(objects)) = node
            && ExiledCards::of(objects).is_some()
        {
            inputs = inputs.union(Inputs::LINKED_POWER);
        } else if let vellum_card::Node::Amount(amount) = node
            && greatest_graveyard_power(amount).is_some()
        {
            inputs = inputs.union(Inputs::GRAVEYARD_POWER);
        } else if let vellum_card::Node::Amount(
            Amount::Distinct(_, Objects::ExiledWithThis)
            | Amount::Count(Objects::ExiledWithThis)
            | Amount::ManaValue(Objects::ExiledWithThis),
        ) = node
        {
            inputs = inputs.union(Inputs::LINKED);
        } else if let vellum_card::Node::Amount(Amount::Count(objects)) = node
            && named_as_exiled(objects).is_some()
        {
            inputs = inputs.union(Inputs::LINKED);
        }
    });
    inputs
}
