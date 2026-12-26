// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Regulator {1}{R}
//! Legendary Artifact
//!
//! Whenever you activate a loyalty ability of a Chandra planeswalker, you may pay {1}. If you do,
//! copy that ability. You may choose new targets for the copy.
//! {1}, {T}, Discard a Mountain card or a red card: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A Mountain card or a red card".
const DISCARDS: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Mountain),
    Filter::Colors(Colors::RED),
]);

pub static CARD: CardDef = Printed::ChandrasRegulator
    .abilities(&[
        Ability::triggered(&Trigger::activates_loyalty(
            you(),
            Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Subtype(Subtype::Chandra),
            ]),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
        ])),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::discard(DISCARDS)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHANDRA: &str = Card::ChandraNovicePyromancer;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Chandra's Regulator pays {1} to copy a loyalty ability of Chandra")
                .interaction(&[CHANDRA])
                .battlefield(P0, &[Card::ChandrasRegulator, CHANDRA, Card::Mountain])
                .actions(&[
                    ME.activates(CHANDRA, 2),
                    ME.targets_player(THEM),
                    stack(2),
                    Resolve,
                    ME.yes(),
                    ME.targets_player(THEM),
                    Resolve,
                    Resolve,
                    THEM.life(16),
                ]),
        ];
}
