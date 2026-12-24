// Generated from the card store by `just card header`: notes go below the end marker.
//! Yenna, Redtooth Regent {2}{G}{W}
//! Legendary Creature — Elf Noble, 4/4
//!
//! {2}, {T}: Choose target enchantment you control that doesn't have the same name as another
//! permanent you control. Create a token that's a copy of it, except it isn't legendary. If the
//! token is an Aura, untap Yenna, then scry 2. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANOTHER_YOU_CONTROL: Filter = yours();

pub static CARD: CardDef = Printed::YennaRedtoothRegent
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                yours(),
                Filter::Not(&Filter::SharesNameWithAnother(&ANOTHER_YOU_CONTROL)),
            ])))
            .effect(&sequence(&[
                create_copy_except(you(), target(), ExceptIx::new(0)),
                if_then(
                    Condition::Is(those(), Filter::Subtype(Subtype::Aura)),
                    &sequence(&[Effect::Untap(this()), scry(you(), 2)]),
                ),
            ]))],
    )
    .excepts(&[CopyException::NOT_LEGENDARY])
    .card();
