// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline of Resonance {2}{R}{R}
//! Enchantment
//!
//! If this card is in your opening hand, you may begin the game with it on the battlefield.
//! Whenever you cast an instant or sorcery spell that targets only a single creature you control,
//! copy that spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEGIN_ON_BATTLEFIELD: PutOnto = PutOnto {
    objects: Objects::This,
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

const ONLY_YOUR_CREATURE: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        Filter::Targets {
            what: &Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            }),
            only: true,
        },
    ]),
);

pub static CARD: CardDef = Printed::LeylineOfResonance
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &put_onto_battlefield(&BEGIN_ON_BATTLEFIELD),
        }),
        Ability::triggered(&ONLY_YOUR_CREATURE).effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
