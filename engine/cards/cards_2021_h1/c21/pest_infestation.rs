// Generated from the card store by `just card header`: notes go below the end marker.
//! Pest Infestation {X}{X}{G}
//! Sorcery
//!
//! Destroy up to X target artifacts and/or enchantments. Create twice X 1/1 black and green Pest
//! creature tokens with "When this token dies, you gain 1 life."
// End of the generated card header.
// Provisional (unread bd6561db6693, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pest Infestation
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::PestInfestation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens_arriving(you(), &PEST, Amount::Times(2, &Amount::X), Arrival::NONE),
        ]))])
    .card()
    .creating(&[&PEST]);
