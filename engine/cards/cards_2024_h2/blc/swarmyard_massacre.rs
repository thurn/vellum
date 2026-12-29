// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarmyard Massacre {3}{B}{B}
//! Sorcery
//!
//! Create two 1/1 green Squirrel creature tokens. Then each creature that isn't an Insect, Rat,
//! Spider, or Squirrel gets -1/-1 until end of turn for each creature you control that's an Insect,
//! Rat, Spider, or Squirrel.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Swarmyard Massacre
static SQUIRREL: CardDef = Token::SquirrelToken.card();

/// "Insect, Rat, Spider, or Squirrel".
const SWARM: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Insect),
    Filter::Subtype(Subtype::Rat),
    Filter::Subtype(Subtype::Spider),
    Filter::Subtype(Subtype::Squirrel),
]);
/// "creature you control that's an Insect, Rat, Spider, or Squirrel", counted.
const YOUR_SWARM: Amount = Amount::Count(&permanents(Filter::All(&[
    SWARM,
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::SwarmyardMassacre
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &SQUIRREL, 2),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Insect)),
                Filter::Not(&Filter::Subtype(Subtype::Rat)),
                Filter::Not(&Filter::Subtype(Subtype::Spider)),
                Filter::Not(&Filter::Subtype(Subtype::Squirrel)),
            ])),
            &[Modification::minus_pt_by(&YOUR_SWARM, &YOUR_SWARM)],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card()
    .creating(&[&SQUIRREL]);
