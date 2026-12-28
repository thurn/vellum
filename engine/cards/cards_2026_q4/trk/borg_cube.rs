// Generated from the card store by `just card header`: notes go below the end marker.
//! Borg Cube {5}{W}{B}
//! Artifact — Spacecraft, 6/6
//!
//! Affinity for artifact creatures
//! Whenever this Spacecraft enters or attacks, assimilate a creature card exiled with it. If you
//! can't, exile up to one target creature. (To assimilate a card, put it onto the battlefield under
//! your control with a +1/+1 counter. It's a Borg artifact creature and loses all other creature
//! types.)
//! Station
//! 12+ | Artifact creatures you control have flying.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

const ARTIFACT_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
]);

const YOUR_ARTIFACT_CREATURES: Objects = permanents(Filter::All(&[ARTIFACT_CREATURE, yours()]));

/// A creature card this Spacecraft exiled. A card another Borg Cube exiled is not among them, and
/// neither is one this Cube exiled before it left the battlefield and came back ([CR 607.2a]).
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
const EXILED_CREATURE_CARD: Objects = matching(&exiled_with_this(), Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::BorgCube
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &YOUR_ARTIFACT_CREATURES,
        ))),
        Ability::triggered(&ENTERS_OR_ATTACKS)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&if_else(
                Condition::Compare(
                    Amount::Count(&EXILED_CREATURE_CARD),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &sequence(&[
                    choose(
                        you(),
                        EXILED_CREATURE_CARD,
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    assimilate(those()),
                ]),
                &exile_linked(target()),
            )),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<12>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
            Modification::grant(0),
        ])),
    ])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: YOUR_ARTIFACT_CREATURES,
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
