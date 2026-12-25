// Generated from the card store by `just card header`: notes go below the end marker.
//! Callous Bloodmage {2}{B}
//! Creature — Vampire Warlock, 2/1
//!
//! When this creature enters, choose one —
//! • Create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
//! • You draw a card and you lose 1 life.
//! • Exile target player's graveyard.
// End of the generated card header.
// Provisional (unread b1d99ca9b6f0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Callous Bloodmage
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::CallousBloodmage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&create_tokens(you(), &PEST, 1), &[]),
            Mode::new(&sequence(&[draw(you(), 1), lose_life(you(), 1)]), &[]),
            Mode::new(
                &exile(graveyard_of(&target_player())),
                &[TargetSpec::player()],
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&PEST]);
