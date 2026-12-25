// Generated from the card store by `just card header`: notes go below the end marker.
//! Assure {G/W}{G/W}
//! Instant
//!
//! Put a +1/+1 counter on target creature. That creature gains indestructible until end of turn.
//!
//! Assemble {4}{G}{W}
//! Instant
//!
//! Create three 2/2 green and white Elf Knight creature tokens with vigilance.
// End of the generated card header.
// Provisional (unread e4c544d5dc0b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Assure // Assemble
static ELF_KNIGHT: CardDef = Token::ElfKnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = card_with_shape(
    Card::AssureAssemble,
    PrintedShape::Assure,
    &[
        Printed::Assure
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    add_counters(target(), CounterKind::PlusOne, 1),
                    modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                        Duration::EndOfTurn,
                    ),
                ]))])
            .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])]),
        Printed::Assemble.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &ELF_KNIGHT,
            3,
        ))]),
    ],
)
.creating(&[&ELF_KNIGHT]);
