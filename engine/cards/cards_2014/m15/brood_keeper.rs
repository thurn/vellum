// Generated from the card store by `just card header`: notes go below the end marker.
//! Brood Keeper {3}{R}
//! Creature — Human Shaman, 2/3
//!
//! Whenever an Aura becomes attached to this creature, create a 2/2 red Dragon creature token with
//! flying. It has "{R}: This creature gets +1/+0 until end of turn."
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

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

pub static CARD: CardDef = Printed::BroodKeeper
    .abilities(&[Ability::triggered(&Trigger::becomes_attached(
        vellum_card::Subject::A(Filter::Subtype(Subtype::Aura)),
        &Filter::OneOf(&Objects::This),
    ))
    .effect(&create_tokens(you(), &DRAGON, 1))])
    .card()
    .creating(&[&DRAGON]);
