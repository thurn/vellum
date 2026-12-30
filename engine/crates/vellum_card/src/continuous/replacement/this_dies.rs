//! A permanent replacing its own death ([`Replaced::ThisDies`]), or that of others
//! ([`Replaced::Dies`], [`Replaced::OtherDies`]), and a card that redirects its own move from anywhere.

use super::{Replaced, Replacement, Rewrite};
use crate::filter::Filter;
use crate::ids::Zone;

impl Replacement {
    /// "If this creature would die, exile it instead" ([CR 614.1a], [CR 700.4]): replaces only
    /// being put into a graveyard from the battlefield, not being milled or discarded.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    pub const THIS_DIES_EXILED: Replacement = Replacement::this_dies_to(Zone::Exile);

    /// "If this permanent would leave the battlefield, exile it instead of putting it anywhere
    /// else" ([CR 614.1a]): replaces every move of it off the battlefield but one into exile. As an
    /// ability that a permanent has, it ends if the permanent loses its abilities, unlike
    /// [`crate::effect::build::exile_instead_if_it_leaves`]. The Eighth Doctor grants it.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const THIS_LEAVES_EXILED: Replacement = Replacement {
        replaces: Replaced::ThisLeaves,
        rewrite: Rewrite::ToZone(Zone::Exile),
    };

    /// "If this creature would die, put it on the bottom of its owner's library instead"
    /// ([CR 614.6](https://yawgatog.com/resources/magic-rules/#R6146)): "If an event is
    /// replaced, it never happens." So it does not die.
    pub const THIS_DIES_TO_LIBRARY_BOTTOM: Replacement = Replacement {
        replaces: Replaced::ThisDies,
        rewrite: Rewrite::ToLibraryBottom,
    };

    /// "If this creature would die, return it to its owner's hand instead. Until that player's next
    /// turn, that player plays with that card revealed in their hand and can't play it."
    /// ([CR 614.6](https://yawgatog.com/resources/magic-rules/#R6146),
    /// [`Rewrite::ToHandRevealedUnplayable`]) Firestorm Phoenix.
    pub const THIS_DIES_TO_HAND_UNPLAYABLE: Replacement = Replacement {
        replaces: Replaced::ThisDies,
        rewrite: Rewrite::ToHandRevealedUnplayable,
    };

    /// "If this permanent would be put into a graveyard, you may put it on top of its owner's
    /// library instead" ([CR 614.1a], [CR 614.6]): "If an event is replaced, it never happens." So
    /// it does not die. A permanent is on the battlefield, so this replaces no other move into a
    /// graveyard. "You" is the permanent's controller. The rules read it of a permanent that is
    /// granted it too. Pulmonic Sliver.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
    pub const THIS_PUT_INTO_GRAVEYARD_MAY_TOP: Replacement = Replacement {
        replaces: Replaced::ThisDies,
        rewrite: Rewrite::MayToLibraryTop,
    };

    /// "If this permanent would die, put it into [instead] instead" ([CR 614.1a], [CR 700.4]):
    /// replaces only being put into a graveyard from the battlefield, not being milled or
    /// discarded.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    pub const fn this_dies_to(instead: Zone) -> Replacement {
        Replacement {
            replaces: Replaced::ThisDies,
            rewrite: Rewrite::ToZone(instead),
        }
    }

    /// "If [a permanent the filter accepts] would die, put it into [instead] instead": "If a
    /// creature dealt damage by this creature this turn would die, exile it instead", whose filter
    /// names [`Filter::DealtDamageByThisThisTurn`]. Incendiary Oracle ([CR 614.1a], see
    /// [CR 700.4]).
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    pub const fn dies_to(objects: &'static Filter, instead: Zone) -> Replacement {
        Replacement {
            replaces: Replaced::Dies(objects),
            rewrite: Rewrite::ToZone(instead),
        }
    }

    /// "If a creature dealt damage by the targeted creature would die, exile that creature instead"
    /// ([CR 614.1a], see [CR 700.4]), of a resolved ability that says "this turn"
    /// ([`crate::effect::build::replace_until`]): a creature of any player to which the ability's first
    /// target dealt damage this turn, before the ability resolved or after it
    /// ([`Filter::DEALT_DAMAGE_BY_TARGET`]). Runesword.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    pub const DIES_DAMAGED_BY_TARGET: Replacement = Replacement {
        replaces: Replaced::PutInto(
            &Filter::All(&[
                Filter::InZone(Zone::Battlefield),
                Filter::Types(crate::Types::CREATURE),
                Filter::DEALT_DAMAGE_BY_TARGET,
            ]),
            Zone::Graveyard,
        ),
        rewrite: Rewrite::ToZone(Zone::Exile),
    };

    /// "If another [permanent the filter accepts] would die, put it into [instead] instead"
    /// ([`Replaced::OtherDies`], see [CR 614.1a]). A card exiled so is linked to the permanent where
    /// another ability of it refers to the cards exiled with it (see [CR 607.2b]). A token is exiled
    /// and then ceases to exist (see CR 111.7). Void Maw.
    ///
    /// [CR 607.2b]: https://yawgatog.com/resources/magic-rules/#R6072b
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn other_dies_to(objects: &'static Filter, instead: Zone) -> Replacement {
        Replacement {
            replaces: Replaced::OtherDies(objects),
            rewrite: Rewrite::ToZone(instead),
        }
    }

    /// "If [this card] would be put into [zone] from anywhere, reveal [this card] and shuffle
    /// it into its owner's library instead" ([`Replaced::ThisPutInto`],
    /// [`Rewrite::RevealAndShuffleIntoLibrary`]), as Darksteel Colossus, Blightsteel
    /// Colossus, Progenitus, Legacy Weapon and Nexus of Fate say of a graveyard. "From
    /// anywhere" names every zone ([CR 113.6b]): "An ability that states which zones it
    /// functions in functions only from those zones." So a card writes
    /// `Ability::replacing(&Replacement::this_shuffled_instead(Zone::Graveyard)).everywhere()`.
    /// Nexus of Fate's ruling: it applies "if it would be put into a graveyard in any way,
    /// including while it's resolving".
    ///
    /// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
    pub const fn this_shuffled_instead(zone: Zone) -> Replacement {
        Replacement {
            replaces: Replaced::ThisPutInto(zone),
            rewrite: Rewrite::RevealAndShuffleIntoLibrary,
        }
    }

    /// "If [this creature] would enter and it wasn't cast or no mana was spent to cast it,
    /// [put it into `instead`] instead" ([`Replaced::ThisEntersUnpaid`]). A copy of the card
    /// with this ability that was not cast for mana goes there too, and a token that would be
    /// such a copy is never on the battlefield. Primeval Spawn.
    pub const fn this_instead_if_unpaid(instead: Zone) -> Replacement {
        Replacement {
            replaces: Replaced::ThisEntersUnpaid,
            rewrite: Rewrite::ToZone(instead),
        }
    }

    /// "If [a permanent the filter accepts] would die, instead exile it and [do something]", with
    /// what is done the ability's effect: `Ability::replacing(&Replacement::exiles_dying(..))
    /// .effect(..)` ([`Rewrite::ExileLinked`]).
    pub const fn exiles_dying(objects: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::Dies(objects),
            rewrite: Rewrite::ExileLinked,
        }
    }

    /// "If [a permanent the filter accepts] would be put into a graveyard from the battlefield, exile
    /// it instead. Return it to the battlefield under its owner's control at the beginning of the
    /// next end step", for [`crate::Effect::ReplaceUntil`], with the return in the face's delayed
    /// ability at `then` ([`Rewrite::ExileUntilNextEndStep`]).
    pub const fn exiles_dying_until_end_step(objects: &'static Filter, then: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Dies(objects),
            rewrite: Rewrite::ExileUntilNextEndStep(crate::AbilityIx::new(then)),
        }
    }

    /// "If [a permanent the filter accepts] would die, exile it instead. When you do, [effect]",
    /// with the effect in the face's [`crate::Trigger::REFLEXIVE`] ability at `then`
    /// ([`Rewrite::ExileThenTrigger`]).
    pub const fn exiles_dying_then(objects: &'static Filter, then: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Dies(objects),
            rewrite: Rewrite::ExileThenTrigger(crate::AbilityIx::new(then)),
        }
    }
}

impl Rewrite {
    /// Gives the single-counter wording the same representation as any other count.
    #[must_use]
    pub const fn explicit_counter_count(self) -> Self {
        if let Self::ToZoneWithCounter(zone, kind) = self {
            Self::ToZoneWithCounters(zone, kind, 1)
        } else {
            self
        }
    }
}
