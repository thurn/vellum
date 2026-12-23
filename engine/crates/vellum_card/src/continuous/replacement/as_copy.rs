//! Replacements that have a permanent enter as a copy of another object.

use super::{Replacement, Rewrite};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::{AbilityIx, ExceptIx};

impl Replacement {
    /// "You may have this enter as a copy of any [permanent the filter accepts] on the
    /// battlefield", "except [the exception at `except` of the face's list]"
    /// ([CR 707.9]): "Copy effects may include modifications or exceptions to the copying
    /// process." It becomes a copy as it enters ([CR 707.5]): "It doesn't enter the
    /// battlefield, and then become a copy of that permanent." Such an effect is applied
    /// before the other replacements of entering ([CR 616.1c]): "If any of the replacement
    /// and/or prevention effects would cause an object to become a copy of another object as
    /// it enters the battlefield, one of them must be chosen." The permanent is chosen, not
    /// targeted ([CR 115.10a]): "Unless that object or player is identified by the word
    /// 'target' in the text of that spell or ability, or the rule for that keyword ability,
    /// it's not a target." Its controller may choose none.
    ///
    /// [CR 707.9]: https://yawgatog.com/resources/magic-rules/#R7079
    /// [CR 707.5]: https://yawgatog.com/resources/magic-rules/#R7075
    /// [CR 616.1c]: https://yawgatog.com/resources/magic-rules/#R6161c
    /// [CR 115.10a]: https://yawgatog.com/resources/magic-rules/#R11510a
    pub const fn enter_as_copy(of: &'static Filter, except: Option<ExceptIx>) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopy {
            of,
            zone: Zone::Battlefield,
            except,
            when_you_do: None,
        })
    }

    /// "You may have this enter as a copy of any [card the filter accepts] in a graveyard",
    /// any player's, "except [the exception at `except`]. When you do, [the linked ability]".
    /// The rules are those of [`Replacement::enter_as_copy`], and the cards are the ones in
    /// the graveyards before the permanent enters. `when_you_do` names a reflexive ability of
    /// the same face, written with [`crate::Trigger::REFLEXIVE`], which triggers as the
    /// permanent enters as the copy ([CR 603.12]): "A resolving spell or ability may allow or
    /// instruct a player to take an action and create a triggered ability that triggers “when
    /// [a player] [does or doesn’t]” take that action". In it, "that card" is the copied card,
    /// [`crate::Objects::TriggeredOn`], which it finds only while that card is still in the
    /// graveyard. Superior Spider-Man.
    ///
    /// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
    pub const fn enter_as_copy_of_card(
        of: &'static Filter,
        except: Option<ExceptIx>,
        when_you_do: Option<AbilityIx>,
    ) -> Replacement {
        Replacement::this_enters(Rewrite::EnterAsCopy {
            of,
            zone: Zone::Graveyard,
            except,
            when_you_do,
        })
    }
}
