// Generated from the card store by `just card header`: notes go below the end marker.
//! Armor of Thorns {1}{G}
//! Enchantment — Aura
//!
//! You may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have
//! been cast, the controller of the permanent it becomes sacrifices it at the beginning of the next
//! cleanup step.
//! Enchant nonblack creature
//! Enchanted creature gets +2/+2.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmorOfThorns
    .casting(&[CastingOption::FlashUntilCleanup])
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARMOR: &str = Card::ArmorOfThorns;
    const BEARS: &str = Prop::GreenCreature;
    const BOLT: &str = Card::LightningBolt;

    /// Casts the Aura as though it had flash.
    const FLASH: Action = Action::Cast {
        player: P0,
        card: ARMOR,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    const fn in_their_turn(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[BOLT])
            .battlefield(P0, &[BEARS, Card::Forest, Card::Forest])
            .battlefield(P1, &[Card::Mountain])
            .hand(P0, &[ARMOR])
            .hand(P1, &[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The permanent stays until the next cleanup step, and inspecting it says so.
        in_their_turn("Armor of Thorns cast at instant speed waits for cleanup").actions(&[
            THEM.passes(),
            FLASH,
            Resolve,
            advance_to(2, TurnStep::End),
            ME.has(Zone::Battlefield, ARMOR, 1),
        ]),
        // Damage is removed before the delayed ability triggers ([CR 514.3a]), so the creature
        // that the Aura kept alive stays.
        //
        // [CR 514.3a]: https://yawgatog.com/resources/magic-rules/#R5143a
        in_their_turn("A creature Armor of Thorns saved from damage survives the sacrifice")
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets(BEARS),
                FLASH,
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Battlefield, BEARS, 1),
                ME.has(Zone::Graveyard, ARMOR, 1),
            ]),
    ];
}
