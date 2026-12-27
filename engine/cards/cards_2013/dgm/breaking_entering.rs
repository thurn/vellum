// Generated from the card store by `just card header`: notes go below the end marker.
//! Breaking {U}{B}
//! Sorcery
//!
//! Target player mills eight cards.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Entering {4}{B}{R}
//! Sorcery
//!
//! Put a creature card from a graveyard onto the battlefield under your control. It gains haste
//! until end of turn.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REANIMATE: &[Effect] = &[
    choose(
        you(),
        cards_in(
            Zone::Graveyard,
            &Players::EachPlayer,
            Filter::Types(Types::CREATURE),
        ),
        Prompt::new(Purpose::Choose).most(1),
    ),
    put_onto_battlefield(&onto_battlefield_under(those(), you())),
    modify(
        those(),
        &[Modification::AddKeywords(Keywords::HASTE)],
        Duration::EndOfTurn,
    ),
];
const BREAKING: Face = Printed::Breaking.abilities(&[Ability::spell()
    .target(&TargetSpec::player())
    .effect(&mill(target_player(), 8))]);
const ENTERING: Face =
    Printed::Entering.abilities(&[Ability::spell().effect(&sequence(REANIMATE))]);

pub static CARD: CardDef = card_with_shape(
    Card::BreakingEntering,
    PrintedShape::Breaking,
    &[
        BREAKING,
        ENTERING,
        Face::fused(
            Card::BreakingEntering,
            &BREAKING,
            &ENTERING,
            &[Ability::spell()
                .target(&TargetSpec::player())
                .effect(&sequence(&[mill(target_player(), 8), sequence(REANIMATE)]))],
        ),
    ],
);
