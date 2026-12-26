// Generated from the card store by `just card header`: notes go below the end marker.
//! Drogskol Infantry {1}{W}
//! Creature — Spirit Soldier, 2/2
//!
//! Disturb {3}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Drogskol Armaments
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2.
//! If Drogskol Armaments would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DrogskolInfantry,
    PrintedShape::DrogskolInfantry,
    &[
        Printed::DrogskolInfantry.casting(&[CastingOption::Disturb(mana("{3}{W}"))]),
        Printed::DrogskolArmaments
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[Modification::ModifyPt(2, 2)],
                }),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Drogskol Armaments"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{3}{W}"))])
            .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INFANTRY: &str = Card::DrogskolInfantry;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Disturb casts Drogskol Armaments from the graveyard on a creature")
                .battlefield(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Prop::Vanilla,
                        Prop::Flier,
                    ],
                )
                .graveyard(P0, &[INFANTRY])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: INFANTRY,
                        face: FaceIx::BACK,
                        costs: Castings::only(0),
                    },
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.controls(Card::DrogskolArmaments, 1),
                    ME.pt(Prop::Vanilla, 4, 3),
                ]),
        ];
}
