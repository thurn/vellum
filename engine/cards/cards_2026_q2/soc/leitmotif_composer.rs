// Generated from the card store by `just card header`: notes go below the end marker.
//! Leitmotif Composer {2}{U}
//! Creature — Human Bard, 2/2
//!
//! Whenever this creature deals combat damage to a player, draw a card.
//! Whenever you cast an instant or sorcery spell with mana value 5 or greater, create a token
//! that's a copy of this creature.
//! {2}{U}: Creatures named Leitmotif Composer can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 323b2fed1a5f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[instant_or_sorcery(), mana_value_at_least(5)]) },
);

pub static CARD: CardDef = Printed::LeitmotifComposer
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
        Ability::triggered(&TRIGGER_0).effect(&create_copy(you(), this())),
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Named("Leitmotif Composer"),
                ]))),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
