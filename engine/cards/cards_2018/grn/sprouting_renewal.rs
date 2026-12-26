// Generated from the card store by `just card header`: notes go below the end marker.
//! Sprouting Renewal {2}{G}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Choose one —
//! • Create a 2/2 green and white Elf Knight creature token with vigilance.
//! • Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sprouting Renewal
static ELF_KNIGHT: CardDef = Token::ElfKnightToken.keywords(Keywords::VIGILANCE).card();
pub static CARD: CardDef = Printed::SproutingRenewal
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&create_tokens(you(), &ELF_KNIGHT, 1), &[]),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
            )],
        ),
    ]))])
    .card()
    .creating(&[&ELF_KNIGHT]);
