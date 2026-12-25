// Generated from the card store by `just card header`: notes go below the end marker.
//! Saruman, the White Hand {1}{U}{B}{R}
//! Legendary Creature — Avatar Wizard, 2/5
//!
//! Whenever you cast a noncreature spell, amass Orcs X, where X is that spell's mana value. (Put X
//! +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a
//! 0/0 black Orc Army creature token first.)
//! Goblins and Orcs you control have ward {2}.
// End of the generated card header.
// Provisional (unread 145c792e8c48, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarumanTheWhiteHand
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .where_x()
            .effect(&Effect::Amass {
                player: you(),
                army: crate::tokens::ORCS,
                count: Amount::ManaValue(Objects::TriggeredOn),
            }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Subtype(Subtype::Orc),
                ]),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
