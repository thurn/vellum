// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Egg {2}{R}
//! Creature — Dragon Egg, 0/2
//!
//! Defender
//! When this creature dies, create a 2/2 red Dragon creature token with flying and "{R}: This token
//! gets +1/+0 until end of turn."
// End of the generated card header.
// Provisional (unread 11f6e9f498e6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dragon Egg
static DRAGON: CardDef = Token::DragonToken
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();

pub static CARD: CardDef = Printed::DragonEgg
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &DRAGON, 1))])
    .card()
    .creating(&[&DRAGON]);
