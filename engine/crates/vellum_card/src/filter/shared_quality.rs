//! The qualities that [`Filter::SharesOneOf`] compares two objects by ([`SharedQuality`]).

use crate::effect::Objects;
use crate::filter::Filter;

/// A quality two objects may have in common, of which [`Filter::SharesOneOf`] asks for at least
/// one: Thought Prison's "a spell that shares a color or mana value with the exiled card". The
/// matcher of a cast reads it of the cards exiled with the ability's source
/// ([`Filter::compares_with_cards`]), and a resolution of any objects it names. The filter keeps
/// the list behind a second reference, so that a [`Filter`] stays 24 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SharedQuality {
    /// A color ([CR 105.1]): "There are five colors in the Magic game: white, blue, black, red,
    /// and green." A colorless object shares none.
    ///
    /// [CR 105.1]: https://yawgatog.com/resources/magic-rules/#R1051
    Color,
    /// The mana value, 0 too. The X of a spell on the stack is its announced value, and that of a
    /// card anywhere else is 0 (see CR 202.3e).
    ManaValue,
    /// A permanent type ([CR 110.4]): "There are six permanent types: artifact, battle, creature,
    /// enchantment, land, and planeswalker." Kindred is a card type and no permanent type, so two
    /// kindred permanents share none by it, which [`Filter::SharesCardTypeWith`] would count. A
    /// resolution reads what it triggered on as it last was, once that has left (see CR 608.2h).
    /// Cloudstone Curio.
    ///
    /// [CR 110.4]: https://yawgatog.com/resources/magic-rules/#R1104
    PermanentType,
    /// A type of mana that both could produce ([CR 106.7]), of the six types, colorless among them:
    /// Mana Web's "that could produce any type of mana that land could produce". What the abilities
    /// cost and whether a permanent is tapped don't matter. A resolution alone reads it, and what it
    /// triggered on as that last was, once that has left (see CR 608.2h).
    ///
    /// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
    ManaCouldProduce,
    /// The power: "with the same power as this creature". A resolution reads its source as it last
    /// was, once that has left (see CR 608.2h).
    Power,
    /// The toughness, read as [`SharedQuality::Power`] is.
    Toughness,
}

impl Filter {
    /// Whether this compares an object with the cards exiled with the filter's source
    /// ([`Filter::SharesOneOf`] of [`Objects::ExiledWithThis`]).
    pub(super) const fn shares_with_exiled(&self) -> bool {
        matches!(self, Filter::SharesOneOf(_, Objects::ExiledWithThis))
    }

    /// Whether it reads what a cost took ([`crate::Objects::Paid`]): it compares an object with
    /// that, or a number with an amount read from it, as "each creature with the same mana value as
    /// the sacrificed creature" does.
    pub const fn names_paid(&self) -> bool {
        self.compares_with_paid()
            || match self.reads_amount() {
                Some(amount) => amount.names_paid(),
                None => false,
            }
    }

    /// Whether it asks, itself or through a filter it is made of, for a name, a card type or another
    /// quality shared with an object a cost took ([`crate::Objects::Paid`]).
    pub const fn compares_with_paid(&self) -> bool {
        if let Filter::SharesCardTypeWith(objects)
        | Filter::SameNameAs(objects)
        | Filter::SharesCreatureTypeWithObjects(objects)
        | Filter::SharesColorWithObjects(objects)
        | Filter::SharesOneOf(_, objects) = self
        {
            return objects.names_paid();
        }
        if let Filter::Not(filter) = self {
            return filter.compares_with_paid();
        }
        if let Filter::All(filters) | Filter::AnyOf(filters) = self {
            let mut i = 0;
            while i < filters.len() {
                if filters[i].compares_with_paid() {
                    return true;
                }
                i += 1;
            }
        }
        false
    }
}
