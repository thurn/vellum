//! Replacements of which tokens are created, and of how many cards are surveilled.

use super::{AddedToken, Replaced, Replacement, Rewrite};
use crate::characteristics::Types;
use crate::definition::CardDef;
use crate::effect::Players;

impl Replacement {
    /// "If one or more [types] tokens would be created under [players'] control, that many
    /// [token]s are created instead." (Divine Visitation). It replaces every token with one of
    /// the `types` and no other. How many there are stays, and how they arrive: tapped,
    /// attacking or with counters ([CR 614.1a]): "Effects that use the word “instead” are
    /// replacement effects." The card lists the token among those it creates
    /// ([`CardDef::tokens`]).
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn creates_instead(
        players: Players,
        types: Types,
        token: &'static CardDef,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Tokens {
                players,
                first_each_turn: false,
                of: Some(types),
            },
            rewrite: Rewrite::CreateInstead(AddedToken(token)),
        }
    }

    /// "You may look at an additional [n] cards each time you surveil." (Enhanced
    /// Surveillance): [players] surveil that many more. The cards looked at may all be kept on
    /// top in any order, so looking at more takes nothing from a player, and nobody is asked
    /// whether to ([CR 701.25a]): "put any number of them into your graveyard and the rest on
    /// top of your library in any order."
    ///
    /// [CR 701.25a]: https://yawgatog.com/resources/magic-rules/#R70125a
    pub const fn surveils_more(players: Players, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Surveil(players),
            rewrite: Rewrite::Plus(n),
        }
    }
}
