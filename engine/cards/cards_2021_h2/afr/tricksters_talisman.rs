// Generated from the card store by `just card header`: notes go below the end marker.
//! Trickster's Talisman {U}
//! Artifact — Equipment
//!
//! Invoke Duplicity — Equipped creature gets +1/+1 and has "Whenever this creature deals combat
//! damage to a player, you may sacrifice Trickster's Talisman. If you do, create a token that's a
//! copy of this creature."
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrickstersTalisman
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &sacrifice(granter())),
            if_then(Condition::Did, &create_copy(you(), this())),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Invoke Duplicity")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TALISMAN: &str = Card::TrickstersTalisman;

    const EQUIPPED: Scenario = Scenario::setup()
        .permanents(
            P0,
            &[Permanent::new(TALISMAN), Permanent::new(Prop::Vanilla)],
        )
        .battlefield(P0, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        EQUIPPED
            .titled("Trickster's Talisman is sacrificed for a copy of the creature that had it")
            .actions(&[
                ME.activates(TALISMAN, 1),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(17),
                Resolve,
                ME.yes(),
                ME.has(Zone::Graveyard, TALISMAN, 1),
                ME.controls(Prop::Vanilla, 2),
            ]),
        EQUIPPED
            .titled("Trickster's Talisman makes no copy when its controller keeps it")
            .actions(&[
                ME.activates(TALISMAN, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.no(),
                ME.controls(TALISMAN, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
    ];
}
