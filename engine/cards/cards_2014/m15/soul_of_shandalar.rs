// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of Shandalar {4}{R}{R}
//! Creature — Avatar, 6/6
//!
//! First strike
//! {3}{R}{R}: This creature deals 3 damage to target player or planeswalker and 3 damage to up to
//! one target creature that player or that planeswalker's controller controls.
//! {3}{R}{R}, Exile this card from your graveyard: It deals 3 damage to target player or
//! planeswalker and 3 damage to up to one target creature that player or that planeswalker's
//! controller controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "Target player or planeswalker" and "up to one target creature that player or that planeswalker's
/// controller controls".
const TARGETS: &[TargetSpec] = &[
    TargetSpec::one(
        TargetKind::PermanentOrPlayer,
        Filter::Types(Types::PLANESWALKER),
    ),
    TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
        .controlled_with_target(0),
];

/// 3 damage to each target at the same time.
const DAMAGE: Effect = Effect::Damage(DamageInstruction::DealDamageSplit {
    from: this(),
    parts: &[
        (Recipients::target(SpecIx::new(0)), Amount::Fixed(3)),
        (Recipients::Permanents(nth_target(1)), Amount::Fixed(3)),
    ],
});

pub static CARD: CardDef = Printed::SoulOfShandalar
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{R}{R}")))
            .targeting(TARGETS)
            .effect(&DAMAGE),
        Ability::activated(Cost::of(
            mana("{3}{R}{R}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .targeting(TARGETS)
        .effect(&DAMAGE),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
