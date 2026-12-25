// Generated from the card store by `just card header`: notes go below the end marker.
//! Call a Surprise Witness {1}{W}
//! Sorcery
//!
//! Return target creature card with mana value 3 or less from your graveyard to the battlefield.
//! Put a flying counter on it. It's a Spirit in addition to its other types.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SMALL_CREATURE_CARD: TargetSpec = TargetSpec::graveyard_card(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    mana_value_at_most(3),
]));

static RETURN: PutOnto = PutOnto {
    objects: target(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::CallASurpriseWitness
    .abilities(&[Ability::spell()
        .target(&SMALL_CREATURE_CARD)
        .effect(&sequence(&[
            put_onto_battlefield(&RETURN),
            add_counters(those(), CounterKind::Flying, 1),
            modify(
                those(),
                &[Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(
                    Subtype::Spirit,
                ))],
                Duration::Indefinite,
            ),
        ]))])
    .card();
