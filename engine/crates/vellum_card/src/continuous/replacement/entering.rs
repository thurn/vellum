//! Common entering and turn-skipping [`Replacement`] constructors.

use super::{Replaced, Replacement, Rewrite};
use crate::effect::Players;
use crate::filter::Filter;

impl Replacement {
    /// "This enters tapped."
    pub const ENTERS_TAPPED: Replacement = Replacement::this_enters(Rewrite::EntersTapped);

    /// "[Objects] enter tapped", from a permanent already on the battlefield.
    pub const fn enter_tapped(objects: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EntersTapped,
        }
    }

    /// "[Permanents] played by [players] enter tapped" ([`Replaced::EntersPlayed`]).
    pub const fn enter_tapped_if_played(objects: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::EntersPlayed(objects),
            rewrite: Rewrite::EntersTapped,
        }
    }

    /// "If [an object] would enter, instead it enters tapped and attacking", from a permanent already
    /// on the battlefield ([`Rewrite::EntersTappedAndAttacking`]). [`crate::Ability::only_if`] says
    /// "while you control an attacking creature". The player it enters under chooses what it attacks
    /// ([CR 508.4]): "If a creature is put onto the battlefield attacking, its controller chooses
    /// which defending player, planeswalker a defending player controls, or battle a defending
    /// player protects it's attacking as it enters the battlefield (unless the effect that put it
    /// onto the battlefield specifies what it's attacking)." So one that an effect already has enter
    /// attacking something attacks that. It was never declared as an attacker. (Kira Nerys,
    /// Firebrand)
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    pub const fn enter_tapped_and_attacking(objects: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EntersTappedAndAttacking,
        }
    }

    /// "If [an object] would enter the battlefield ..., it enters under [player's] control instead"
    /// ([`Rewrite::EntersUnder`]), "you" being the controller of the spell or ability that started
    /// it. It is started by [`crate::Effect::ReplaceUntil`] and never a static ability. Under whose
    /// control the object would enter is a part of the filter, read of the object as it would exist
    /// on the battlefield: "under an opponent's control" is [`Filter::Whose`] of
    /// [`Players::EachOpponent`]. It applies to an object that enters by any means, a token among
    /// them, and before every other replacement of how it enters ([CR 616.1b]): "If any of the
    /// replacement and/or prevention effects would modify under whose control an object would enter
    /// the battlefield, one of them must be chosen." (Gather Specimens)
    ///
    /// [CR 616.1b]: https://yawgatog.com/resources/magic-rules/#R6161b
    pub const fn enter_under(objects: &'static Filter, player: Players) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EntersUnder(player),
        }
    }

    /// "This enters prepared" (see CR 723.3a).
    pub const ENTERS_PREPARED: Replacement = Replacement::this_enters(Rewrite::EntersPrepared);

    /// "If it's neither day nor night, it becomes day as this creature enters"
    /// ([`Rewrite::BecomesDay`]): Firmament Sage's and Brimstone Vandal's.
    pub const BECOMES_DAY_AS_ENTERS: Replacement = Replacement::this_enters(Rewrite::BecomesDay);

    /// If you would begin your turn while this permanent is tapped, you may skip that turn
    /// instead. If you do, untap this permanent.
    pub const SKIP_TURN_TO_UNTAP: Replacement = Replacement {
        replaces: Replaced::BeginTurn,
        rewrite: Rewrite::MaySkipTurnToUntap,
    };

    /// "As [an object] enters, it becomes a 7/7 Dinosaur creature in addition to its other types",
    /// from a permanent already on the battlefield ([`Rewrite::EnterModified`]). `changes` may add
    /// card types and subtypes and set a base power and toughness. (Displaced Dinosaurs)
    pub const fn enter_modified(
        objects: &'static Filter,
        changes: &'static [crate::Modification],
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EnterModified(changes),
        }
    }

    /// "If one or more [objects] would enter from exile or after being cast from exile, their owners
    /// shuffle them into their libraries instead" ([`Replaced::EntersFromExile`],
    /// [`Rewrite::ShuffleIntoLibrary`]). It is started by [`crate::Effect::ReplaceUntil`] and never a
    /// static ability. (Don't Blink)
    pub const fn shuffled_entering_from_exile(objects: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::EntersFromExile(objects),
            rewrite: Rewrite::ShuffleIntoLibrary,
        }
    }
}
