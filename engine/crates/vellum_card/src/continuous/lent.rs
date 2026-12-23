//! What a lending effect gives and takes: which abilities, and from which cards
//! ([`super::Modification::Lend`]).

use crate::filter::Filter;

/// Which abilities a lending effect ([`super::Modification::Lend`]) gives to the affected
/// permanents and which cards they come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Lent {
    /// Which cards lend their abilities.
    pub from: LentFrom,
    /// Which abilities of each lending card are lent.
    pub which: Lends,
}

/// Which cards a lending effect ([`Lent`]) takes abilities from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LentFrom {
    /// The cards exiled with the permanent the lending static ability is on (see [CR 607.2a])
    /// that the filter accepts.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    ExiledWithThis(Filter),
    /// The cards in all graveyards that the filter accepts.
    Graveyards(Filter),
    /// The card last chosen for the permanent the lending static ability is on
    /// ([`crate::Effect::ChooseFor`]), while it is in exile: "the last chosen card", as Koh,
    /// the Face Stealer says.
    LastChosen,
}

/// Which kinds of abilities of each lending card a lending effect ([`Lent`]) gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lends {
    /// Every activated ability, including activated mana abilities and level up, and no
    /// static or triggered ability.
    Activated,
    /// Every activated ability, as [`Lends::Activated`] says, and every triggered ability. An
    /// ability that names the card it is printed on means the permanent that has it
    /// ([CR 201.5]): "Text that refers to the object it’s on by name means just that particular
    /// object".
    ///
    /// [CR 201.5]: https://yawgatog.com/resources/magic-rules/#R2015
    ActivatedAndTriggered,
}

impl Lends {
    /// Whether triggered abilities are lent too.
    pub const fn triggered(self) -> bool {
        matches!(self, Lends::ActivatedAndTriggered)
    }
}
