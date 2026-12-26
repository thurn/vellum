// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrorhall Mimic {3}{U}
//! Creature — Spirit, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except it's a
//! Spirit in addition to its other types.
//! Disturb {3}{U}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Ghastly Mimicry
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, create a token that's a copy of enchanted creature, except it's
//! a Spirit in addition to its other types.
//! If Ghastly Mimicry would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MirrorhallMimic,
    PrintedShape::MirrorhallMimic,
    &[
        Printed::MirrorhallMimic
            .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
                &Filter::Types(Types::CREATURE),
                Some(ExceptIx::new(0)),
            ))])
            .casting(&[CastingOption::Disturb(mana("{3}{U}{U}"))])
            .excepts(&[CopyException(&[CopyChange::AddSubtype(Subtype::Spirit)])]),
        Printed::GhastlyMimicry
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &create_copy_except(you(), Objects::AttachedTo, ExceptIx::new(0)),
                ),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Ghastly Mimicry"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{3}{U}{U}"))])
            .excepts(&[CopyException(&[CopyChange::AddSubtype(Subtype::Spirit)])]),
    ],
);
