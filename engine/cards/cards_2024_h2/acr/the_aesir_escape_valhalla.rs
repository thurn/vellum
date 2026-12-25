// Generated from the card store by `just card header`: notes go below the end marker.
//! The Aesir Escape Valhalla {2}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Exile a permanent card from your graveyard. You gain life equal to its mana value.
//! II — Put a number of +1/+1 counters on target creature you control equal to the mana value of
//! the exiled card.
//! III — Return this Saga and the exiled card to their owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RETURNED: Objects = Objects::And(&this(), &exiled_with_this());

pub static CARD: CardDef = Printed::TheAesirEscapeValhalla
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::PERMANENT),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile_linked(those()),
            Effect::GainLife {
                player: you(),
                amount: Amount::ManaValue(exiled_with_this()),
            },
        ])),
        Ability::chapter(2)
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::ManaValue(exiled_with_this()),
            }),
        Ability::chapter(3).effect(&return_to_hand(RETURNED)),
    ])
    .card();
