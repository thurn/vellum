// Generated from the card store by `just card header`: notes go below the end marker.
//! Glamdring {2}
//! Legendary Artifact — Equipment
//!
//! Equipped creature has first strike and gets +1/+0 for each instant and sorcery card in your
//! graveyard.
//! Whenever equipped creature deals combat damage to a player, you may cast an instant or sorcery
//! spell from your hand with mana value less than or equal to that damage without paying its mana
//! cost.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::Glamdring
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::pt_by(
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    )),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                ),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            vellum_card::Subject::AttachedTo,
            vellum_card::Dealing::Combat,
            vellum_card::DealtTo::Player,
        ))
        .effect(&may_cast_on(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
            &const {
                CastTerms::FREE.spells(
                    const {
                        &Filter::All(&[
                            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                            Filter::stat(
                                Stat::ManaValue,
                                Comparison::AtMost,
                                StatValue::Amount(&Amount::Carried),
                            ),
                        ])
                    },
                )
            },
        )),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AXE: &str = Card::LavaAxe;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Glamdring offers no spell with mana value over the damage dealt")
                .interaction(&[AXE])
                .hand(P0, &[AXE])
                .battlefield(
                    P0,
                    &[
                        Card::Glamdring,
                        Prop::Vanilla,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.activates(Card::Glamdring, 2),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(18),
                    ME.has(Zone::Hand, AXE, 1),
                ]),
        ];
}
