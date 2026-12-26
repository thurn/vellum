// Generated from the card store by `just card header`: notes go below the end marker.
//! Wedding Announcement {2}{W}
//! Enchantment
//!
//! At the beginning of your end step, put an invitation counter on this enchantment. If you
//! attacked with two or more creatures this turn, draw a card. Otherwise, create a 1/1 white Human
//! creature token. Then if this enchantment has three or more invitation counters on it, transform
//! it.
//!
//! Wedding Festivity
//! Enchantment
//!
//! Creatures you control get +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN: CardDef = Token::HumanToken.card();

const INVITATIONS: Amount = Amount::Counters(Objects::This, CounterKind::Invitation);

pub static CARD: CardDef = card_with_shape(
    Card::WeddingAnnouncement,
    PrintedShape::WeddingAnnouncement,
    &[
        Printed::WeddingAnnouncement.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::You,
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::Invitation, 1),
            if_else(
                Condition::Compare(
                    Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ),
                &draw(you(), 1),
                &create_tokens(you(), &HUMAN, 1),
            ),
            if_then(
                Condition::Compare(INVITATIONS, Comparison::AtLeast, Amount::Fixed(3)),
                &transform(this()),
            ),
        ]))]),
        Printed::WeddingFestivity.abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), Filter::Whose(&Players::You)])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        })]),
    ],
)
.creating(&[&HUMAN]);
