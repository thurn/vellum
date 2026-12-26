// Generated from the card store by `just card header`: notes go below the end marker.
//! Dancing Sword {1}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+1.
//! When equipped creature dies, you may have this Equipment become a 2/1 Construct artifact
//! creature with flying and ward {1}. If you do, it isn't an Equipment.
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DancingSword
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 1)],
        }),
        Ability::triggered(
            &const { Trigger::of(TriggerEvent::Dies, vellum_card::Subject::AttachedTo) },
        )
        .effect(&sequence(&[
            may(
                you(),
                &modify(
                    this(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(1)),
                        Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                        Modification::SetSubtype(Subtype::Construct),
                        Modification::AddKeywords(Keywords::FLYING),
                        Modification::grant(0),
                    ],
                    Duration::Indefinite,
                ),
            ),
            if_then(
                if_you_do(),
                &modify(
                    this(),
                    &[Modification::RemoveSubtype(Subtype::Equipment)],
                    Duration::Indefinite,
                ),
            ),
        ])),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .wordings(&[Wording::of(1).refers(&[(2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWORD: &str = Card::DancingSword;
    const BEARS: &str = Card::GrizzlyBears;
    const BOLT: &str = Card::LightningBolt;

    const EQUIPPED_BEARS_DIE: Scenario = Scenario::setup()
        .interaction(&[BOLT])
        .battlefield(P0, &[SWORD, BEARS, Card::Plains, Card::Mountain])
        .hand(P0, &[BOLT]);

    pub const SCENARIOS: &[Scenario] = &[
        EQUIPPED_BEARS_DIE
            .titled("it becomes a 2/1 flying Construct and is no longer an Equipment")
            .actions(&[
                ME.activates(SWORD, 2),
                Resolve,
                ME.pt(BEARS, 4, 3),
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                ME.yes(),
                ME.creature(SWORD, true),
                ME.pt(SWORD, 2, 1),
                ME.has_subtype(SWORD, Subtype::Construct, true),
                ME.has_subtype(SWORD, Subtype::Equipment, false),
            ]),
        EQUIPPED_BEARS_DIE
            .titled("its controller may leave it an Equipment")
            .actions(&[
                ME.activates(SWORD, 2),
                Resolve,
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                ME.no(),
                ME.creature(SWORD, false),
                ME.has_subtype(SWORD, Subtype::Equipment, true),
            ]),
    ];
}
