// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercy Killing {2}{G/W}
//! Instant
//!
//! Target creature's controller sacrifices it, then creates X 1/1 green and white Elf Warrior
//! creature tokens, where X is that creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::MercyKilling
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            sacrifice(target()),
            create_tokens_arriving(
                controller_of(target()),
                &ELF_WARRIOR,
                Amount::Power(target()),
                Arrival::NONE,
            ),
        ]))])
    .card()
    .creating(&[&ELF_WARRIOR]);
