//! What the layers read as they read the cards exiled with a permanent or in graveyards, and
//! whether a change in exile can change their results.
//!
//! Implements: none. Names the inputs that mark the layers' results stale.

use vellum_card::{Amount, Objects};

use super::super::{greatest_graveyard_power, named_as_exiled};
use super::Inputs;
use crate::{layout::Layout, query::ExiledCards, state::State};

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

impl<L: Layout> State<L> {
    /// Whether a card joining or leaving the cards exiled with a permanent can change a layer
    /// result ([`Inputs::LINKED`]).
    #[inline]
    pub(crate) fn layers_read_linked(&self) -> bool {
        self.layer_inputs.contains(Inputs::LINKED)
    }

    /// Whether a card entering exile can change a layer result ([`Inputs::EXILE`]). A card is
    /// linked to the permanent that exiled it afterwards.
    #[inline]
    pub(crate) fn layers_read_exile(&self) -> bool {
        self.layer_inputs.contains(Inputs::EXILE)
    }

    /// Whether a card leaving exile can change a layer result: a permanent counts the cards in
    /// exile, or reads those exiled with it.
    #[inline]
    pub(crate) fn layers_read_leaving_exile(&self) -> bool {
        self.layer_inputs.0 & Inputs::EXILE.union(Inputs::LINKED).0 != 0
    }
}
