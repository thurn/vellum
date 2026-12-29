// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghoulcaller Gisa {3}{B}{B}
//! Legendary Creature — Human Wizard, 3/4
//!
//! {B}, {T}, Sacrifice another creature: Create X 2/2 black Zombie creature tokens, where X is the
//! sacrificed creature's power.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ghoulcaller Gisa
static ZOMBIE: CardDef = Token::ZombieTokenB22CreatureZombie.card();

pub static CARD: CardDef = Printed::GhoulcallerGisa
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ],
    ))
    .where_x()
    .effect(&create_tokens_arriving(
        you(),
        &ZOMBIE,
        Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&ZOMBIE]);
