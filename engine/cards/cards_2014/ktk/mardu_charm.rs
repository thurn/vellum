// Generated from the card store by `just card header`: notes go below the end marker.
//! Mardu Charm {R}{W}{B}
//! Instant
//!
//! Choose one —
//! • Mardu Charm deals 4 damage to target creature.
//! • Create two 1/1 white Warrior creature tokens. They gain first strike until end of turn.
//! • Target opponent reveals their hand. You choose a noncreature, nonland card from it. That
//! player discards that card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WARRIOR: CardDef = Token::WarriorToken.card();
pub static CARD: CardDef = Printed::MarduCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &sequence(&[
                create_tokens(you(), &WARRIOR, 2),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                    Duration::EndOfTurn,
                ),
            ]),
            &[],
        ),
        Mode::new(
            &sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &target_player(),
                        Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND))),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ]),
            &[TargetSpec::opponent()],
        ),
    ]))])
    .card()
    .creating(&[&WARRIOR]);
