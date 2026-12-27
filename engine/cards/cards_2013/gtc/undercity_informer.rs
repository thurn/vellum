// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity Informer {2}{B}
//! Creature — Human Rogue, 2/3
//!
//! {1}, Sacrifice a creature: Target player reveals cards from the top of their library until they
//! reveal a land card, then puts those cards into their graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndercityInformer
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .target(&TargetSpec::player())
    .effect(&sequence(&[
        reveal_until(target_player(), land()),
        put_into_graveyard(those()),
    ]))])
    .card();
