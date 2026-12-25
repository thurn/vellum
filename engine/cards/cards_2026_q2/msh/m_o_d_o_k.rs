// Generated from the card store by `just card header`: notes go below the end marker.
//! M.O.D.O.K. {3}{B}{B}
//! Legendary Artifact Creature — Villain, 2/2
//!
//! Flying, lifelink
//! Mental Organism — Pay 3 life: M.O.D.O.K. connives. Activate only during your turn. (Draw a card,
//! then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
//! Designed Only for Killing — Creatures your opponents control get -1/-1.
// End of the generated card header.
// Provisional (unread 5ea294686021, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MODOK
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(3)]))
            .during_your_turn()
            .effect(&connives(this())),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Mental Organism"),
        FlavorWord::new(1, "Designed Only for Killing"),
    ])
    .card();
