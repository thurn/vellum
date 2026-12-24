// Generated from the card store by `just card header`: notes go below the end marker.
//! Inkshape Demonstrator {3}{W}
//! Creature — Elephant Cleric, 3/4
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this creature
//! gets +1/+0 and gains lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 8cd7f3f47f5e, rulings, ui): `just set debt` says what is left to settle.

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

pub static CARD: CardDef = Printed::InkshapeDemonstrator
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&TRIGGER_0).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Repartee")])
    .card();
