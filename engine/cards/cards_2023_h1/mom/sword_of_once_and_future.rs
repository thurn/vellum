// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Once and Future {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has protection from blue and from black.
//! Whenever equipped creature deals combat damage to a player, surveil 2. Then you may cast an
//! instant or sorcery spell with mana value 2 or less from your graveyard without paying its mana
//! cost. If that spell would be put into your graveyard, exile it instead.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHEAP_SPELL_IN_YOUR_GRAVEYARD: Objects =
    cards_in(Zone::Graveyard, &Players::You, Filter::Any);

pub static CARD: CardDef = Printed::SwordOfOnceAndFuture
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::Colors(Colors::BLUE)),
                Modification::AddProtection(Protection::Colors(Colors::BLACK)),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            vellum_card::Subject::AttachedTo,
            vellum_card::Dealing::Combat,
            vellum_card::DealtTo::Player,
        ))
        .effect(&sequence(&[
            surveil(you(), 2),
            may_cast_on(
                you(),
                CHEAP_SPELL_IN_YOUR_GRAVEYARD,
                &const {
                    CastTerms::FREE.exiled_instead().spells(
                        const {
                            &Filter::All(&[
                                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                                mana_value_at_most(2),
                            ])
                        },
                    )
                },
            ),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWORD: &str = Card::SwordOfOnceAndFuture;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sword of Once and Future casts a cheap instant after combat damage")
                .interaction(&[BOLT])
                .battlefield(P0, &[SWORD, Prop::Vanilla, Card::Island, Card::Island])
                .graveyard(P0, &[BOLT])
                .library(P0, &[Card::Island, Card::Island, Card::Island])
                .actions(&[
                    ME.activates(SWORD, 2),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    advance_to(1, TurnStep::CombatDamage),
                    Resolve,
                    ME.done_picking(),
                    ME.chooses(DecisionKind::CastOffer, BOLT),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.has(Zone::Exile, BOLT, 1),
                ]),
        ];
}
