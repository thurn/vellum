// Generated from the card store by `just card header`: notes go below the end marker.
//! Artificer's Hex {B}
//! Enchantment — Aura
//!
//! Enchant Equipment
//! At the beginning of your upkeep, if enchanted Equipment is attached to a creature, destroy that
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtificersHex
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Subtype(Subtype::Equipment))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Is(
                Objects::AttachedToOf(&Objects::AttachedTo),
                Filter::Types(Types::CREATURE),
            ))
            .effect(&destroy(Objects::AttachedToOf(&Objects::AttachedTo))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HEX: &str = Card::ArtificersHex;
    const SWORD: &str = Prop::Equipment;

    /// Player 0 puts the Hex on an Equipment.
    const EQUIPPED: Scenario = Scenario::setup()
        .at(1, P0, TurnStep::PostcombatMain)
        .hand(P0, &[HEX])
        .battlefield(P0, &[SWORD, Card::Swamp, Card::Mountain, Card::Plains]);

    pub const SCENARIOS: &[Scenario] = &[
        EQUIPPED
            .titled("the upkeep destroys the creature the enchanted Equipment is on")
            .battlefield(P0, &[SWORD, Card::Swamp, Card::Mountain, Prop::Vanilla])
            .actions(&[
                ME.casts(HEX),
                Resolve,
                ME.activates(SWORD, 1),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.controls(SWORD, 1),
                ME.controls(HEX, 1),
            ]),
        EQUIPPED
            .titled("nothing triggers while the Equipment is attached to nothing")
            .battlefield(P0, &[SWORD, Card::Swamp, Prop::Vanilla])
            .actions(&[
                ME.casts(HEX),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                stack(0),
                ME.controls(Prop::Vanilla, 1),
            ]),
        EQUIPPED
            .titled("the Hex destroyed in response still finds the equipped creature")
            .battlefield(
                P0,
                &[
                    SWORD,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[HEX, Card::Disenchant])
            .interaction(&[Card::Disenchant])
            .actions(&[
                ME.casts(HEX),
                Resolve,
                ME.activates(SWORD, 1),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.casts(Card::Disenchant),
                ME.targets(HEX),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        EQUIPPED
            .titled("the Equipment destroyed in response leaves the creature alive")
            .battlefield(
                P0,
                &[
                    SWORD,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[HEX, Card::Disenchant])
            .interaction(&[Card::Disenchant])
            .actions(&[
                ME.casts(HEX),
                Resolve,
                ME.activates(SWORD, 1),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.casts(Card::Disenchant),
                ME.targets(SWORD),
                Resolve,
                Resolve,
                ME.controls(Prop::Vanilla, 1),
            ]),
        EQUIPPED
            .titled("an Equipment phased out in response leaves the creature alive")
            .battlefield(
                P0,
                &[
                    SWORD,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[HEX, Card::RealityRipple])
            .interaction(&[Card::RealityRipple])
            .actions(&[
                ME.casts(HEX),
                Resolve,
                ME.activates(SWORD, 1),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.casts(Card::RealityRipple),
                ME.targets(SWORD),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 0),
            ]),
        EQUIPPED
            .titled("an Equipment unattached in response leaves the creature alive")
            .battlefield(
                P0,
                &[
                    SWORD,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[HEX, Card::Unsummon])
            .interaction(&[Card::Unsummon])
            .actions(&[
                ME.casts(HEX),
                Resolve,
                ME.activates(SWORD, 1),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.casts(Card::Unsummon),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 0),
            ]),
        EQUIPPED
            .titled("an Equipment moved in response destroys the creature it moved to")
            .battlefield(
                P0,
                &[
                    SWORD,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[HEX, Card::MagneticTheft])
            .interaction(&[Card::MagneticTheft])
            .actions(&[
                ME.casts(HEX),
                Resolve,
                ME.activates(SWORD, 1),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.passes(),
                ME.passes(),
                ME.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                ME.casts(Card::MagneticTheft),
                ME.targets(Prop::GreenCreature),
                Resolve,
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
    ];
}
