// Generated from the card store by `just card header`: notes go below the end marker.
//! Gisa, Glorious Resurrector {2}{B}{B}
//! Legendary Creature — Human Wizard, 4/4
//!
//! If a creature an opponent controls would die, exile it instead.
//! At the beginning of your upkeep, put all creature cards exiled with Gisa onto the battlefield
//! under your control. They gain decayed. (A creature with decayed can't block. When it attacks,
//! sacrifice it at end of combat.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENTS_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
    Filter::InZone(Zone::Battlefield),
]);

pub static CARD: CardDef = Printed::GisaGloriousResurrector
    .abilities(&[
        Ability::replacing(&Replacement::exiles_dying(&OPPONENTS_CREATURE)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                ..onto_battlefield_under(
                    matching(&Objects::ExiledWithThis, Filter::Types(Types::CREATURE)),
                    you(),
                )
            }),
            modify(
                those(),
                &[
                    Modification::AddKeywords(Keywords::DECAYED),
                    Modification::grant(0),
                ],
                Duration::Indefinite,
            ),
        ])),
        Ability::decayed_sacrifice(),
    ])
    // What "they gain decayed" gives each creature.
    .grants(&[Ability::decayed(2)])
    .card();
