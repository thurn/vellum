// Generated from the card store by `just card header`: notes go below the end marker.
//! Farid, Enterprising Salvager {2}{R}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Whenever a nontoken artifact you control is put into a graveyard from the battlefield, create a
//! colorless artifact token named Scrap.
//! {1}{R}, Sacrifice an artifact: Choose one —
//! • Put a +1/+1 counter on Farid. It gains menace until end of turn.
//! • Goad target creature.
//! • Discard a card, then draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKEN_ARTIFACT_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Not(&Filter::Token),
        yours(),
    ])),
);
static SCRAP: CardDef = Token::Scrap.card();

pub static CARD: CardDef = Printed::FaridEnterprisingSalvager
    .abilities(&[
        Ability::triggered(&NONTOKEN_ARTIFACT_DIES).effect(&create_tokens(you(), &SCRAP, 1)),
        Ability::activated_modal(
            Cost::of(
                mana("{1}{R}"),
                &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
            ),
            &Modal::choose_one(&[
                Mode::new(
                    &sequence(&[
                        add_counters(this(), CounterKind::PlusOne, 1),
                        modify(
                            this(),
                            &[Modification::AddKeywords(Keywords::MENACE)],
                            Duration::EndOfTurn,
                        ),
                    ]),
                    &[],
                ),
                Mode::new(&goad(target()), &[TargetSpec::creature()]),
                Mode::new(&sequence(&[discard(you(), 1), draw(you(), 1)]), &[]),
            ]),
        ),
    ])
    .card()
    .creating(&[&SCRAP]);
