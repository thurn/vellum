// Generated from the card store by `just card header`: notes go below the end marker.
//! Raggadragga, Goreguts Boss {2}{R}{G}
//! Legendary Creature — Human Boar, 4/4
//!
//! Each creature you control with a mana ability gets +2/+2.
//! Whenever a creature you control with a mana ability attacks, untap it.
//! Whenever you cast a spell, if at least seven mana was spent to cast it, untap target creature.
//! It gets +7/+7 and gains trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature you control with a mana ability".
const YOUR_MANA_CREATURE: Filter = Filter::All(&[creature(), Filter::HasManaAbility, yours()]);

pub static CARD: CardDef = Printed::RaggadraggaGoregutsBoss
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(YOUR_MANA_CREATURE),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            vellum_card::Subject::A(YOUR_MANA_CREATURE),
        ))
        .effect(&Effect::Untap(Objects::TriggeredOn)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .only_if(&Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Untap(target()),
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(7, 7),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[
        Wording::of(0).says_each(),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
