// Generated from the card store by `just card header`: notes go below the end marker.
//! Living History {1}{R}
//! Enchantment
//!
//! When this enchantment enters, create a 2/2 red and white Spirit creature token.
//! Whenever you attack, if a card left your graveyard this turn, target attacking creature gets
//! +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 84458d44e7a6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Living History
static SPIRIT: CardDef = Token::SpiritTokenWr22.card();

pub static CARD: CardDef = Printed::LivingHistory
    .abilities(&[
        when_enters(&create_tokens(you(), &SPIRIT, 1)),
        Ability::triggered(&Trigger::attack(Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsLeftGraveyard, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&SPIRIT]);
