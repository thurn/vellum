// Generated from the card store by `just card header`: notes go below the end marker.
//! Swift Warkite {4}{B}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! When this creature enters, you may put a creature card with mana value 3 or less from your hand
//! or graveyard onto the battlefield. That creature gains haste. Return it to your hand at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SMALL_CREATURE: Filter = Filter::All(&[creature(), mana_value_at_most(3)]);

/// The delayed trigger carries the permanent, so it does nothing to one that has left the
/// battlefield, even if it came back as a new object.
pub static CARD: CardDef = Printed::SwiftWarkite
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            may_choose_hidden(
                you(),
                Objects::And(
                    &cards_in(Zone::Hand, &Players::You, SMALL_CREATURE),
                    &cards_in(Zone::Graveyard, &Players::You, SMALL_CREATURE),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
            if_then(
                Condition::OnBattlefield(those()),
                &sequence(&[
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::Indefinite,
                    ),
                    delay_with(1, those()),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .card();
