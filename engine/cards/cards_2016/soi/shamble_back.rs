// Generated from the card store by `just card header`: notes go below the end marker.
//! Shamble Back {B}
//! Sorcery
//!
//! Exile target creature card from a graveyard. Create a 2/2 black Zombie creature token. You gain
//! 2 life.
// End of the generated card header.
// Provisional (unread 6a9a6f1f0c43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Shamble Back
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::ShambleBack
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            exile(target()),
            create_tokens(you(), &ZOMBIE, 1),
            gain_life(you(), 2),
        ]))])
    .card()
    .creating(&[&ZOMBIE]);
