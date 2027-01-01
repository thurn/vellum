// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimbus Champion {5}{U}
//! Creature — Avatar Warrior, 4/4
//!
//! Flying
//! Whenever this creature attacks, you may return target creature to its owner's hand if that
//! creature's power is less than or equal to the number of Warriors your team controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimbusChampion
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::creature())
        // The power is compared only as the ability resolves, so any creature is a legal
        // target.
        .effect(&if_then(
            Condition::Compare(
                Amount::Power(target()),
                Comparison::AtMost,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Warrior),
                    your_teams(),
                ]))),
            ),
            &may(you(), &return_to_hand(target())),
        ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NIMBUS: &str = Card::NimbusChampion;
    const WARRIOR: &str = Card::ElvishWarrior;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Nimbus Champion leaves a creature with more power than its Warriors")
            .battlefield(P0, &[NIMBUS])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(NIMBUS),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("Nimbus Champion returns a creature once a second Warrior counts")
            .battlefield(P0, &[NIMBUS, WARRIOR])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(NIMBUS),
                ME.done_attacking(),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.yes(),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
    ];
}
