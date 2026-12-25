// Generated from the card store by `just card header`: notes go below the end marker.
//! Incubation {G/U}
//! Sorcery
//!
//! Look at the top five cards of your library. You may reveal a creature card from among them and
//! put it into your hand. Put the rest on the bottom of your library in a random order.
//!
//! Incongruity {1}{G}{U}
//! Instant
//!
//! Exile target creature. That creature's controller creates a 3/3 green Frog Lizard creature
//! token.
// End of the generated card header.
// Provisional (unread 2489f6c2898f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Incubation // Incongruity
static FROG_LIZARD: CardDef = Token::FrogLizardToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::IncubationIncongruity,
    PrintedShape::Incubation,
    &[
        Printed::Incubation.abilities(&[Ability::spell().effect(&dig(
            you(),
            5,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
            LibraryOrder::Random,
        ))]),
        Printed::Incongruity
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    exile(target()),
                    create_tokens(controller_of(nth_target(0)), &FROG_LIZARD, 1),
                ]))])
            .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])]),
    ],
)
.creating(&[&FROG_LIZARD]);
