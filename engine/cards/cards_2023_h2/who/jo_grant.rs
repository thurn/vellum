// Generated from the card store by `just card header`: notes go below the end marker.
//! Jo Grant {2}{W}
//! Legendary Creature — Human Soldier, 3/2
//!
//! Each historic card in your hand has cycling {2}{W}. ({2}{W}, Discard that card: Draw a card.)
//! Whenever you cycle a card, put a +1/+1 counter on Jo Grant.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each historic card in your hand".
const HISTORIC_IN_HAND: Filter = Filter::All(&[
    Filter::Historic,
    Filter::InZone(Zone::Hand),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::JoGrant
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(HISTORIC_IN_HAND),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
        Ability::triggered(
            &const { Trigger::cycles(Players::You, vellum_card::Subject::A(Filter::Any)) },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .grants(&[Ability::cycling(mana("{2}{W}"))])
    .card();
