// Generated from the card store by `just card header`: notes go below the end marker.
//! Beck {G}{U}
//! Sorcery
//!
//! Whenever a creature enters this turn, you may draw a card.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Call {4}{W}{U}
//! Sorcery
//!
//! Create four 1/1 white Bird creature tokens with flying.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::Types(Types::CREATURE)),
)
.until(Duration::EndOfTurn);
const DRAW: Ability = Ability::triggered(&ENTERS).effect(&may(you(), &draw(you(), 1)));
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();
const BIRDS: Effect = create_tokens(you(), &BIRD, 4);
const BECK: Face = Printed::Beck.abilities(&[Ability::spell().effect(&grant_trigger(1)), DRAW]);
const CALL: Face = Printed::Call.abilities(&[Ability::spell().effect(&BIRDS)]);

pub static CARD: CardDef = card_with_shape(
    Card::BeckCall,
    PrintedShape::Beck,
    &[
        BECK,
        CALL,
        Face::fused(
            Card::BeckCall,
            &BECK,
            &CALL,
            &[
                Ability::spell().effect(&sequence(&[grant_trigger(1), BIRDS])),
                DRAW,
            ],
        ),
    ],
)
.creating(&[&BIRD]);
