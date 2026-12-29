// Generated from the card store by `just card header`: notes go below the end marker.
//! Aphelia, Viper Whisperer {1}{B}
//! Legendary Creature — Gorgon Assassin, 1/3
//!
//! Deathtouch
//! Whenever Aphelia attacks, you may pay {1}{B/G}. If you do, create a 1/1 black Snake creature
//! token with deathtouch.
//! {4}{B}: Until end of turn, whenever one or more Gorgons and/or Snakes you control deal combat
//! damage to a player, that player loses half their life, rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Aphelia, Viper Whisperer
static SNAKE: CardDef = Token::SnakeToken.keywords(Keywords::DEATHTOUCH).card();

const GORGON_OR_SNAKE: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Gorgon),
        Filter::Subtype(Subtype::Snake),
    ]),
    yours(),
]);

pub static CARD: CardDef = Printed::ApheliaViperWhisperer
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        whenever_attacks(&sequence(&[
            may_pay(you(), mana("{1}{B/G}")),
            if_then(if_you_do(), &create_tokens(you(), &SNAKE, 1)),
        ])),
        Ability::activated(Cost::mana(mana("{4}{B}"))).effect(&grant_trigger(2)),
        Ability::triggered(
            &Trigger::combat_damage_batch(GORGON_OR_SNAKE, Players::EachPlayer)
                .until(Duration::EndOfTurn),
        )
        .effect(&Effect::LoseLife {
            player: that_player(),
            amount: Amount::Half {
                of: &Amount::Life(that_player()),
                round_up: true,
            },
        }),
    ])
    .card()
    .creating(&[&SNAKE]);
