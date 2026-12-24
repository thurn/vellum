// Generated from the card store by `just card header`: notes go below the end marker.
//! Inkling Mascot {W}{B}
//! Creature — Inkling Cat, 2/2
//!
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this creature
//! gains flying until end of turn. Surveil 1. (Look at the top card of your library. You may put it
//! into your graveyard.)
// End of the generated card header.
// Provisional (unread bd3dc76953c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            instant_or_sorcery(),
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                only: false,
            },
        ])
    },
);

pub static CARD: CardDef = Printed::InklingMascot
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ),
        surveil(you(), 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Repartee")])
    .card();
