// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran's Voice {R}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! Tap enchanted creature: Target creature other than the creature tapped this way gets +2/+1 until
//! end of turn. Activate only if enchanted creature is untapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The creature tapped this way" (see CR 608.2k): the enchanted creature as the ability is
/// activated, though the Aura may move afterwards.
const OTHER_CREATURE: Filter = Filter::All(&[
    creature(),
    Filter::Not(&Filter::OneOf(&Objects::Paid(CostAction::Tap))),
]);

pub static CARD: CardDef = Printed::VeteransVoice
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(creature_you_control())),
        Ability::activated(Cost::part(&CostPart::tap_n(
            Filter::OneOf(&Objects::AttachedTo),
            1,
        )))
        .only_if(&Condition::Is(Objects::AttachedTo, untapped()))
        .target(&TargetSpec::permanent(OTHER_CREATURE))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VOICE: &str = Card::VeteransVoice;
    const FINESSE: &str = Card::AuraFinesse;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Veteran's Voice can't target the creature it taps")
            .battlefield(P0, &[Card::Mountain, Prop::Vanilla, Prop::GreenCreature])
            .hand(P0, &[VOICE])
            .actions(&[
                ME.casts(VOICE),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.activates(VOICE, 1),
                Resolve,
                ME.pt(Prop::GreenCreature, 4, 3),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        // The creature that was not tapped stays a legal target once it is the enchanted one.
        Scenario::new("Veteran's Voice moves onto its target in response")
            .interaction(&[FINESSE])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Island,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    Prop::Flier,
                ],
            )
            .hand(P0, &[VOICE, FINESSE])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(VOICE),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.activates(VOICE, 1),
                ME.targets(Prop::GreenCreature),
                ME.casts(FINESSE),
                ME.targets(Prop::GreenCreature),
                Resolve,
                Resolve,
                ME.pt(Prop::GreenCreature, 4, 3),
            ]),
    ];
}
