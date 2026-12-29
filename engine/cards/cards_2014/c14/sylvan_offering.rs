// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Offering {X}{G}
//! Sorcery
//!
//! Choose an opponent. You and that player each create an X/X green Treefolk creature token.
//! Choose an opponent. You and that player each create X 1/1 green Elf Warrior creature tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sylvan Offering
use vellum_card::SizedTokens;
static TREEFOLK: CardDef = Token::TreefolkToken
    .abilities(&[Ability::sized_by_x()])
    .card();
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();
static SIZED_TREEFOLK: SizedTokens = SizedTokens {
    player: Players::YouAndChosen,
    token: &TREEFOLK,
    count: Amount::Fixed(1),
    size: Amount::X,
};

pub static CARD: CardDef = Printed::SylvanOffering
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::Opponent),
        Effect::CreateSizedTokens(&SIZED_TREEFOLK),
        choose_value(you(), ChosenKind::Opponent),
        create_tokens_arriving(Players::YouAndChosen, &ELF_WARRIOR, x(), Arrival::NONE),
    ]))])
    .card()
    .creating(&[&TREEFOLK, &ELF_WARRIOR]);
