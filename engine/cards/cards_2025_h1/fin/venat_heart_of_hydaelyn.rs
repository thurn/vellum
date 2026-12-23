// Generated from the card store by `just card header`: notes go below the end marker.
//! Venat, Heart of Hydaelyn {1}{W}{W}
//! Legendary Creature — Elder Wizard, 3/3
//!
//! Whenever you cast a legendary spell, draw a card. This ability triggers only once each turn.
//! Hero's Sundering — {7}, {T}: Exile target nonland permanent. Transform Venat. Activate only as a
//! sorcery.
//!
//! Hydaelyn, the Mothercrystal
//! Legendary Creature — God, 4/4
//!
//! Indestructible
//! Blessing of Light — At the beginning of combat on your turn, put a +1/+1 counter on another
//! target creature you control. Until your next turn, it gains indestructible. If that creature is
//! legendary, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    card_with_shape(
        Card::VenatHeartOfHydaelyn,
        PrintedShape::VenatHeartOfHydaelyn,
        &[
            Printed::VenatHeartOfHydaelyn
                .abilities(&[
                    Ability::triggered(
                        &const {
                            Trigger::casts(Players::You, Filter::Supertypes(Supertypes::LEGENDARY))
                        },
                    )
                    .triggers_once_each_turn()
                    .effect(&draw(you(), 1)),
                    Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP]))
                        .as_a_sorcery()
                        .target(&TargetSpec::permanent(nonland()))
                        .effect(&sequence(&[exile(target()), transform(this())])),
                ])
                .flavor_words(&[FlavorWord::new(1, "Hero's Sundering")]),
            Printed::HydaelynTheMothercrystal
                .keywords(Keywords::INDESTRUCTIBLE)
                .abilities(&[Ability::triggered(&Trigger::step(
                    TurnStep::BeginningOfCombat,
                    Players::You,
                ))
                .target(&TargetSpec::permanent(creature_you_control()).other())
                .effect(&sequence(&[
                    add_counters(target(), CounterKind::PlusOne, 1),
                    modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                        Duration::UntilYourNextTurn,
                    ),
                    if_then(
                        Condition::Is(target(), Filter::Supertypes(Supertypes::LEGENDARY)),
                        &draw(you(), 1),
                    ),
                ]))])
                .flavor_words(&[FlavorWord::new(0, "Blessing of Light")]),
        ],
    );
