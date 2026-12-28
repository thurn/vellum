// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter Soldier, Icy Assassin {W}{B}
//! Legendary Creature — Human Assassin Villain, 2/2
//!
//! Vigilance, menace
//! Winter Soldier gets +2/+0 for each Equipment attached to him.
//! {3}{W}{B}: Return this card from your graveyard to the battlefield with a finality counter on
//! him. Then you may attach an Equipment you control to him. (If a creature with a finality counter
//! on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::WinterSoldierIcyAssassin
    .keywords(Keywords::MENACE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::AttachedTo(&Objects::This),
                    ]))),
                ),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::mana(mana("{3}{W}{B}")))
            .in_graveyard()
            .effect(&sequence(&[
                put_onto_battlefield(&PutOnto {
                    objects: this(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
                // The returned creature is a new object, so it is held by name.
                for_each_object(
                    those(),
                    &sequence(&[
                        may_choose(
                            you(),
                            permanents(Filter::All(&[
                                Filter::Subtype(Subtype::Equipment),
                                Filter::Whose(&Players::You),
                            ])),
                            Prompt::new(Purpose::AttachWhich).most(1),
                        ),
                        attach(those(), Objects::Each),
                    ]),
                ),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1)
            .joined(&[Join::StopThen])
            .refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SOLDIER: &str = Card::WinterSoldierIcyAssassin;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Winter Soldier returns from the graveyard and takes up an Equipment")
                .graveyard(P0, &[SOLDIER])
                .battlefield(
                    P0,
                    &[
                        Prop::Equipment,
                        Card::Plains,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .actions(&[
                    ME.activates(SOLDIER, 1),
                    Resolve,
                    ME.yes(),
                    ME.pt(SOLDIER, 5, 3),
                ]),
        ];
}
