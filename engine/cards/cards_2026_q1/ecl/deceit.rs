// Generated from the card store by `just card header`: notes go below the end marker.
//! Deceit {4}{U/B}{U/B}
//! Creature — Elemental Incarnation, 5/5
//!
//! When this creature enters, if {U}{U} was spent to cast it, return up to one other target nonland
//! permanent to its owner's hand.
//! When this creature enters, if {B}{B} was spent to cast it, target opponent reveals their hand.
//! You choose a nonland card from it. That player discards that card.
//! Evoke {U/B}{U/B}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deceit
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::SpentMana(mana("{U}{U}")))
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )
                .other(),
            )
            .effect(&return_to_hand(target())),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::SpentMana(mana("{B}{B}")))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{U/B}{U/B}"),
        parts: &[],
    }])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(1).refers(&[
            (1, Reference::It),
            (2, Reference::It),
            (3, Reference::That(ReferenceNoun::Card)),
        ]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
