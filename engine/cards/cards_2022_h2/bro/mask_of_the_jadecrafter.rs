// Generated from the card store by `just card header`: notes go below the end marker.
//! Mask of the Jadecrafter {2}
//! Artifact
//!
//! {X}, {T}, Sacrifice this artifact: Create an X/X colorless Golem artifact creature token.
//! Activate only as a sorcery.
//! Unearth {2}{G} ({2}{G}: Return this card from your graveyard to the battlefield. Exile it at the
//! beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (unread 56e65eb444bb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mask of the Jadecrafter
use vellum_card::SizedTokens;
static GOLEM: CardDef = Token::GolemToken.abilities(&[Ability::sized_by_x()]).card();
static SIZED_GOLEM: SizedTokens = SizedTokens {
    player: you(),
    token: &GOLEM,
    count: Amount::Fixed(1),
    size: Amount::X,
};

pub static CARD: CardDef = Printed::MaskOfTheJadecrafter
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .effect(&Effect::CreateSizedTokens(&SIZED_GOLEM)),
        Ability::unearth(mana("{2}{G}"), 2),
        Ability::unearth_exile(),
    ])
    .card()
    .creating(&[&GOLEM]);
