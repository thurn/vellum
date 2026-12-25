// Generated from the card store by `just card header`: notes go below the end marker.
//! Delina, Wild Mage {3}{R}
//! Legendary Creature — Elf Shaman, 3/2
//!
//! Whenever Delina attacks, choose target creature you control, then roll a d20.
//! 1—14 | Create a tapped and attacking token that's a copy of that creature, except it's not
//! legendary and it has "At end of combat, exile this token."
//! 15—20 | Create one of those tokens. You may roll again.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Create a tapped and attacking token that's a copy of that creature, except it's not
/// legendary and it has 'At end of combat, exile this token.'"
const COPY: Effect = create_copies_arriving(
    you(),
    target(),
    Amount::Fixed(1),
    Some(ExceptIx::new(0)),
    &Arrival::attacking(Players::EachOpponent),
);

pub static CARD: CardDef = Printed::DelinaWildMage
    .abilities(&[whenever_attacks(&Effect::roll_d(
        20,
        &[
            row(1, 14, &[COPY]),
            row(15, 20, &[COPY, may(you(), &Effect::RollAgain)]),
        ],
    ))
    .target(&TargetSpec::permanent(creature_you_control()))])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer))
            .effect(&exile(this())),
    ])
    .excepts(&[CopyException(&[
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DELINA: &str = Card::DelinaWildMage;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Delina's copies attack and are exiled as combat ends")
            .rolls(&[15, 14])
            .battlefield(P0, &[DELINA])
            .actions(&[
                ME.attacks_with(DELINA),
                Resolve,
                ME.yes(),
                // The copies are not legendary, so all three stay and deal combat damage.
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(11),
                ME.controls(DELINA, 1),
            ]),
        Scenario::new("Delina's controller may stop rolling")
            .rolls(&[20])
            .battlefield(P0, &[DELINA])
            .actions(&[
                ME.attacks_with(DELINA),
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
            ]),
    ];
}
