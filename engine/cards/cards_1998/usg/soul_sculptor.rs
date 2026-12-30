// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Sculptor {2}{W}
//! Creature — Human, 1/1
//!
//! {1}{W}, {T}: Target creature becomes an enchantment and loses all abilities until a player casts
//! a creature spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulSculptor
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(creature()))
            .effect(&modify(
                target(),
                &[
                    Modification::SetTypes(Types::ENCHANTMENT),
                    Modification::LoseAllAbilities,
                ],
                Duration::UntilPlayerCasts(&Filter::Types(Types::CREATURE)),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCULPTOR: &str = Card::SoulSculptor;
    const TIM: &str = Card::ProdigalSorcerer;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Soul Sculptor's effect lasts through a noncreature spell")
            .interaction(&[TIM])
            .battlefield(
                P0,
                &[SCULPTOR, TIM, Card::Plains, Card::Plains, Card::Plains],
            )
            .hand(P0, &[Prop::Equipment, Prop::ColorlessCreature])
            .actions(&[
                ME.can_activate(TIM, true),
                ME.activates(SCULPTOR, 0),
                ME.targets(TIM),
                Resolve,
                ME.creature(TIM, false),
                ME.can_activate(TIM, false),
                ME.casts(Prop::Equipment),
                Resolve,
                ME.creature(TIM, false),
                // Casting the creature spell ends the effect before the spell resolves.
                ME.casts(Prop::ColorlessCreature),
                ME.creature(TIM, true),
                ME.can_activate(TIM, true),
            ]),
        // The Equipment comes off as the enchantment stops being a creature, and stays off when it
        // is one again.
        Scenario::new("Soul Sculptor has an Equipment come off the creature")
            .interaction(&[TIM])
            .battlefield(
                P0,
                &[
                    SCULPTOR,
                    TIM,
                    Prop::Equipment,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Prop::ColorlessCreature])
            .actions(&[
                ME.activates(Prop::Equipment, 1),
                ME.targets(TIM),
                Resolve,
                ME.pt(TIM, 2, 2),
                ME.activates(SCULPTOR, 0),
                ME.targets(TIM),
                Resolve,
                ME.creature(TIM, false),
                ME.casts(Prop::ColorlessCreature),
                ME.creature(TIM, true),
                ME.pt(TIM, 1, 1),
            ]),
    ];
}
