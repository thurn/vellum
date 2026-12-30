//! Replacements of which tokens are created, and of how many cards are surveilled.

use super::{AddedToken, Replaced, Replacement, Rewrite};
use crate::characteristics::Types;
use crate::definition::CardDef;
use crate::effect::Players;
use crate::filter::Filter;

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

    /// "Each token that would be created under [players'] control is created under [creator's]
    /// control instead" ([`Rewrite::CreateUnder`]), "you" being the controller of the spell or
    /// ability that started it. It is started by [`crate::Effect::ReplaceUntil`] and never a static
    /// ability. The creator is the player who creates the tokens, and so their owner ([CR 111.2]):
    /// "The player who creates a token is its owner." How many there are and what they are stays,
    /// and they enter tapped and with counters as they would have. (Crafty Cutpurse)
    ///
    /// [CR 111.2]: https://yawgatog.com/resources/magic-rules/#R1112
    pub const fn tokens_created_under(players: Players, creator: Players) -> Replacement {
        Replacement::tokens_created(players, Rewrite::CreateUnder(creator))
    }

    /// "The first time you would create one or more tokens during each of your turns, you may
    /// instead choose [a permanent `among` accepts] other than [this] and create that many tokens
    /// that are copies of [it]." (Esix, Fractal Bloom) On your own turn, optionally use a different
    /// creature as the copy source for the whole first creation event. Declining uses that time
    /// up, and so does an event with nothing to choose. How many there are stays ([CR 614.1a]):
    /// "Effects that use the word “instead” are replacement effects." The permanent may be any
    /// player's and is no target.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn first_tokens_as_chosen_copies(among: &'static Filter) -> Replacement {
        Replacement::tokens_created(Players::You, Rewrite::FirstTokensAsChosenCopies(among))
            .first_each_turn()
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
