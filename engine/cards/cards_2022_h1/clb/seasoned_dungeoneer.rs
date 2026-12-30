// Generated from the card store by `just card header`: notes go below the end marker.
//! Seasoned Dungeoneer {3}{W}
//! Creature — Human Warrior, 3/4
//!
//! When this creature enters, you take the initiative.
//! Whenever you attack, target attacking Cleric, Rogue, Warrior, or Wizard gains protection from
//! creatures until end of turn. It explores. (Reveal the top card of your library. Put that card
//! into your hand if it's a land. Otherwise, put a +1/+1 counter on the creature, then put the card
//! back or put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Attacking Cleric, Rogue, Warrior, or Wizard", whoever controls it.
const ADVENTURER: Filter = Filter::All(&[
    Filter::Attacking,
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Cleric),
        Filter::Subtype(Subtype::Rogue),
        Filter::Subtype(Subtype::Warrior),
        Filter::Subtype(Subtype::Wizard),
    ]),
]);

pub static CARD: CardDef = Printed::SeasonedDungeoneer
    .abilities(&[
        when_enters(&take_initiative(you())),
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::permanent(ADVENTURER))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddProtection(Protection::From(
                        &Filter::Types(Types::CREATURE),
                    ))],
                    Duration::EndOfTurn,
                ),
                explore(target()),
            ])),
    ])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
