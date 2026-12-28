// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Opulence {R}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever enchanted player is attacked, create a Gold token. Each opponent attacking that player
//! does the same. (A Gold token is an artifact with "Sacrifice this token: Add one mana of any
//! color.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOLD: CardDef = Token::GoldToken.card();

/// "Each opponent attacking that player": one who controls a creature that is attacking them as the
/// ability resolves.
const OPPONENTS_ATTACKING_THAT_PLAYER: Players = Players::Who(
    &Players::EachOpponent,
    &exists(&permanents(Filter::All(&[
        creature(),
        yours(),
        Filter::AttackingPlayer(&Players::ThatPlayer),
    ]))),
);

pub static CARD: CardDef = Printed::CurseOfOpulence
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::enchanted_player_is_attacked()).effect(&sequence(&[
            create_tokens(you(), &GOLD, 1),
            create_tokens(OPPONENTS_ATTACKING_THAT_PLAYER, &GOLD, 1),
        ])),
    ])
    .card()
    .creating(&[&GOLD]);
