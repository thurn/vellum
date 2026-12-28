// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf, Party Guest {1}{U}{R}{W}
//! Legendary Creature — Avatar Wizard, 3/4
//!
//! At the beginning of combat on your turn, you may cast an instant or sorcery spell with mana
//! value X or less from your hand without paying its mana cost, where X is twice the number of
//! legendary Wizards you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY_WIZARDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Supertypes(Supertypes::LEGENDARY),
    Filter::Subtype(Subtype::Wizard),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::GandalfPartyGuest
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &may_cast_free(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                        Filter::stat(
                            Stat::ManaValue,
                            Comparison::AtMost,
                            StatValue::Amount(&Amount::Times(2, &LEGENDARY_WIZARDS)),
                        ),
                    ]),
                ),
            ),
        ),
    ])
    .card();
