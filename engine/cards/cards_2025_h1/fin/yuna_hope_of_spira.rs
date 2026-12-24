// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuna, Hope of Spira {3}{G}{W}
//! Legendary Creature — Human Cleric, 3/5
//!
//! During your turn, Yuna and enchantment creatures you control have trample, lifelink, and ward
//! {2}.
//! At the beginning of your end step, return up to one target enchantment card from your graveyard
//! to the battlefield with a finality counter on it. (If a permanent with a finality counter on it
//! would be put into a graveyard from the battlefield, exile it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Return ... to the battlefield with a finality counter on it."
const RETURNED: PutOnto = PutOnto {
    counters: &[(CounterKind::Finality, Amount::Fixed(1))],
    ..onto_battlefield_under(target(), you())
};

pub static CARD: CardDef = Printed::YunaHopeOfSpira
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            // Yuna has the abilities once, also while she is an enchantment.
            affected: permanents(Filter::AnyOf(&[
                Filter::OneOf(&Objects::This),
                Filter::All(&[creature(), Filter::Types(Types::ENCHANTMENT), yours()]),
            ])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::LIFELINK)),
                Modification::grant(0),
            ],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()]),
            ))
            .effect(&put_onto_battlefield(&RETURNED)),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
