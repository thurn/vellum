// Generated from the card store by `just card header`: notes go below the end marker.
//! Boneclad Necromancer {3}{B}{B}
//! Creature — Human Wizard, 3/3
//!
//! When this creature enters, you may exile target creature card from a graveyard. If you do,
//! create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (unread 0f69e4df0a3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Boneclad Necromancer
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::BonecladNecromancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            may(you(), &exile(target())),
            if_then(Condition::Did, &create_tokens(you(), &ZOMBIE, 1)),
        ]))])
    .card()
    .creating(&[&ZOMBIE]);
