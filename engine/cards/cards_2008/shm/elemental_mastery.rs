// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Mastery {3}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: Create X 1/1 red Elemental creature tokens with haste, where X is
//! this creature's power. Exile them at the beginning of the next end step."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEMENTAL: CardDef = Token::ElementalTokenR.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::ElementalMastery
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Grant(GrantIx::new(0))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .where_x()
        .effect(&sequence(&[
            create_tokens_arriving(you(), &ELEMENTAL, Amount::Power(this()), Arrival::NONE),
            delay_with(2, those()),
        ]))])
    .card()
    .creating(&[&ELEMENTAL]);
