// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion of Rhonas {3}{G}
//! Creature — Jackal Warrior, 3/3
//!
//! You may exert this creature as it attacks. When you do, you may put a creature card from your
//! hand onto the battlefield. (An exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (unread d2bb64f751b5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChampionOfRhonas
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
