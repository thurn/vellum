// Generated from the card store by `just card header`: notes go below the end marker.
//! Jailbreak {1}{W}
//! Sorcery
//!
//! Return target permanent card in an opponent's graveyard to the battlefield under their control.
//! When that permanent enters, return up to one target permanent card with equal or lesser mana
//! value from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A permanent card with equal or lesser mana value from your graveyard", than the one that
/// entered.
const NO_GREATER: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    yours(),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Carried),
    ),
]);

pub static CARD: CardDef = Printed::Jailbreak
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                put_onto_battlefield(&onto_battlefield(target())),
                reflexive_carrying(Condition::Did, 1, &Amount::ManaValue(those())),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                NO_GREATER,
            ))
            .effect(&put_onto_battlefield(&onto_battlefield(target()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::Jailbreak;
    const BEAR: &str = Prop::GreenCreature;
    const DREADMAW: &str = Card::ColossalDreadmaw;

    pub const SCENARIOS: &[Scenario] = &[
        // The Bears' mana value caps the second target, so the Dreadmaw stays.
        Scenario::new("Jailbreak returns a card no greater than the one that entered")
            .interaction(&[DREADMAW])
            .hand(P0, &[SPELL])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .graveyard(P0, &[DREADMAW, BEAR])
            .graveyard(P1, &[BEAR])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.target_count(1),
                Resolve,
                THEM.controls(BEAR, 1),
                ME.controls(BEAR, 1),
                ME.has(Zone::Graveyard, DREADMAW, 1),
            ]),
    ];
}
