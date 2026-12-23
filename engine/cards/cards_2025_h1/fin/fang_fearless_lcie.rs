// Generated from the card store by `just card header`: notes go below the end marker.
//! Fang, Fearless l'Cie {2}{B}
//! Legendary Creature — Human Warrior, 2/3
//!
//! Whenever one or more cards leave your graveyard, you draw a card and you lose 1 life. This
//! ability triggers only once each turn.
//! (Melds with Vanille, Cheerful l'Cie.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// "One or more cards" is one trigger however many leave at once. With "only once each turn" the
// ability triggers the same whether it listens for each card or for the group.
const CARDS_LEAVE: Trigger = Trigger::leaves_graveyard(Players::You, Filter::Any);

static DRAW_AND_LOSE: Effect = sequence(&[draw(you(), 1), lose_life(you(), 1)]);

pub static CARD: CardDef = card_with_shape(
    Card::FangFearlessLcie,
    PrintedShape::FangFearlessLcie,
    &[
        Printed::FangFearlessLcie.abilities(&[Ability::triggered(&CARDS_LEAVE)
            .triggers_once_each_turn()
            .effect(&DRAW_AND_LOSE)]),
    ],
);
