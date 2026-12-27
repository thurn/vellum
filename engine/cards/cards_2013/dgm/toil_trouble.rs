// Generated from the card store by `just card header`: notes go below the end marker.
//! Toil {2}{B}
//! Sorcery
//!
//! Target player draws two cards and loses 2 life.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Trouble {2}{R}
//! Sorcery
//!
//! Trouble deals damage to target player equal to the number of cards in that player's hand.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FIRST_HAND: Objects = cards_in(Zone::Hand, &target_player(), Filter::Any);
const SECOND_HAND: Objects = cards_in(Zone::Hand, &nth_target_player(1), Filter::Any);
const PLAYER: TargetSpec = TargetSpec::player();
const TOIL_FIRST: Effect = sequence(&[draw(target_player(), 2), lose_life(target_player(), 2)]);
const TROUBLE_ALONE: Effect = Effect::DealDamage {
    to: Recipients::Players(target_player()),
    amount: Amount::Count(&FIRST_HAND),
};
const TROUBLE_SECOND: Effect = Effect::DealDamage {
    to: Recipients::Players(nth_target_player(1)),
    amount: Amount::Count(&SECOND_HAND),
};
const TOIL: Face = Printed::Toil.abilities(&[Ability::spell().target(&PLAYER).effect(&TOIL_FIRST)]);
const TROUBLE: Face =
    Printed::Trouble.abilities(&[Ability::spell().target(&PLAYER).effect(&TROUBLE_ALONE)]);

pub static CARD: CardDef = card_with_shape(
    Card::ToilTrouble,
    PrintedShape::Toil,
    &[
        TOIL,
        TROUBLE,
        Face::fused(
            Card::ToilTrouble,
            &TOIL,
            &TROUBLE,
            &[Ability::spell()
                .targeting(&[PLAYER, PLAYER])
                .effect(&sequence(&[TOIL_FIRST, TROUBLE_SECOND]))],
        ),
    ],
);
