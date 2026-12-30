// Generated from the card store by `just card header`: notes go below the end marker.
//! Intellect Devourer {3}{B}
//! Creature — Horror, 2/4
//!
//! Devour Intellect — When this creature enters, each opponent exiles a card from their hand until
//! this creature leaves the battlefield.
//! Body Thief — You may play lands and cast spells from among cards exiled with this creature. If
//! you cast a spell this way, you may spend mana as though it were mana of any color to cast it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::IntellectDevourer
    .abilities(&[
        when_enters(&sequence(&[
            for_each_player(
                Players::EachOpponent,
                &choose(
                    that_player(),
                    hand_of(&that_player()),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
            ),
            exile_until_this_leaves(those()),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayExiledWithThis,
            when: When::AsUsual,
        }),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Devour Intellect"),
        FlavorWord::new(1, "Body Thief"),
    ])
    .card();
