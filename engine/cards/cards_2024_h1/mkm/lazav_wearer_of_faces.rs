// Generated from the card store by `just card header`: notes go below the end marker.
//! Lazav, Wearer of Faces {U}{B}
//! Legendary Creature — Shapeshifter Detective, 2/3
//!
//! Whenever Lazav attacks, exile target card from a graveyard, then investigate. (Create a Clue
//! token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
//! Whenever you sacrifice a Clue, you may have Lazav become a copy of a creature card exiled with
//! it until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};
use vellum_card::Subject;

pub static CARD: CardDef = Printed::LazavWearerOfFaces
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&sequence(&[exile_linked(target()), investigate()])),
        Ability::triggered(&Trigger::sacrifices(
            Players::You,
            Subject::A(Filter::Subtype(Subtype::Clue)),
        ))
        .effect(&sequence(&[
            may_choose(
                you(),
                matching(&Objects::ExiledWithThis, creature()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            become_copy(this(), those(), Duration::EndOfTurn),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&CLUE]);
