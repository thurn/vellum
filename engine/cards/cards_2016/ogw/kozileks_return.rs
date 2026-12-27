// Generated from the card store by `just card header`: notes go below the end marker.
//! Kozilek's Return {2}{R}
//! Instant
//!
//! Devoid (This card has no color.)
//! Kozilek's Return deals 2 damage to each creature.
//! Whenever you cast an Eldrazi creature spell with mana value 7 or greater, you may exile this
//! card from your graveyard. If you do, this card deals 5 damage to each creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Eldrazi),
            mana_value_at_least(7),
        ])
    },
);

pub static CARD: CardDef = Printed::KozileksReturn
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(2),
        }),
        Ability::triggered(&TRIGGER_0)
            .in_graveyard()
            .effect(&sequence(&[
                may(you(), &exile(this())),
                if_then(
                    Condition::Did,
                    &Effect::DealDamage {
                        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                        amount: Amount::Fixed(5),
                    },
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The card leaves the graveyard while the trigger waits, so it can't be exiled and
        // no damage follows.
        Scenario::new("Kozilek's Return deals no damage once it has left the graveyard")
            .interaction(&[Card::TormodsCrypt, Card::UlamogsCrusher])
            .graveyard(P0, &[Card::KozileksReturn])
            .hand(P0, &[Card::UlamogsCrusher])
            .battlefield(P0, &[Card::Mountain; 8])
            .battlefield(P1, &[Card::TormodsCrypt, Card::GrizzlyBears])
            .actions(&[
                ME.casts(Card::UlamogsCrusher),
                THEM.activates(Card::TormodsCrypt, 0),
                THEM.targets_player(ME),
                Resolve,
                Resolve,
                THEM.controls(Card::GrizzlyBears, 1),
            ]),
    ];
}
