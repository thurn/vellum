// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenform {2}{U}
//! Sorcery
//!
//! Exile target artifact or creature. Its controller creates a 1/1 blue Bird creature token with
//! flying.
//! Foretell {U} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread 1f11d35e5b82, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ravenform
static BIRD: CardDef = Token::BirdTokenU.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::Ravenform
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                create_tokens(controller_of(nth_target(0)), &BIRD, 1),
            ])),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{U}"))])
    .card()
    .creating(&[&BIRD]);
