// Generated from the card store by `just card header`: notes go below the end marker.
//! Ayara, Widow of the Realm {1}{B}{B}
//! Legendary Creature — Elf Noble, 3/3
//!
//! {T}, Sacrifice another creature or artifact: Ayara deals X damage to target opponent or battle
//! and you gain X life, where X is the sacrificed permanent's mana value.
//! {5}{R/P}: Transform Ayara. Activate only as a sorcery. ({R/P} can be paid with either {R} or 2
//! life.)
//!
//! Ayara, Furnace Queen
//! Legendary Creature — Phyrexian Elf Noble, 4/4
//!
//! At the beginning of combat on your turn, return up to one target artifact or creature card from
//! your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end
//! step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "Where X is the sacrificed permanent's mana value."
static SACRIFICED: Amount = Amount::ManaValue(Objects::Paid(CostAction::Sacrifice));

pub static CARD: CardDef = card_with_shape(
    Card::AyaraWidowOfTheRealm,
    PrintedShape::AyaraWidowOfTheRealm,
    &[
        Printed::AyaraWidowOfTheRealm.abilities(&[
            Ability::activated(Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::Types(
                    Types::CREATURE.union(Types::ARTIFACT),
                )),
            ]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::BATTLE),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: SACRIFICED,
                },
                Effect::GainLife {
                    player: you(),
                    amount: SACRIFICED,
                },
            ])),
            Ability::activated(Cost::mana(mana("{R/P}{5}")))
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
        Printed::AyaraFurnaceQueen.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                .target(
                    &TargetSpec::graveyard_card(Filter::All(&[
                        Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                        Filter::Owned(&Players::You),
                    ]))
                    .optional(),
                )
                .effect(&sequence(&[
                    return_to_battlefield(target()),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::Indefinite,
                    ),
                    delay_with(1, those()),
                ])),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&exile(carried_object())),
        ]),
    ],
);
