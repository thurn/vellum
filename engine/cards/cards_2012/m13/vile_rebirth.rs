// Generated from the card store by `just card header`: notes go below the end marker.
//! Vile Rebirth {B}
//! Instant
//!
//! Exile target creature card from a graveyard. Create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (unread 4150b4d712b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vile Rebirth
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::VileRebirth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            exile(target()),
            create_tokens(you(), &ZOMBIE, 1),
        ]))])
    .card()
    .creating(&[&ZOMBIE]);
