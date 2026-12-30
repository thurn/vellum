// Generated from the card store by `just card header`: notes go below the end marker.
//! Pact Weapon {3}{B}
//! Artifact — Equipment
//!
//! As long as this Equipment is attached to a creature, you don't lose the game for having 0 or
//! less life.
//! Whenever equipped creature attacks, draw a card and reveal it. The creature gets +X/+X until end
//! of turn and you lose X life, where X is that card's mana value.
//! Equip—Discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PactWeapon
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::DONT_LOSE_AT_ZERO_LIFE),
            when: When::AsUsual,
        })
        .only_if(&Condition::Is(Objects::AttachedTo, creature())),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            vellum_card::Subject::AttachedTo,
        ))
        .where_x()
        .effect(&sequence(&[
            draw(you(), 1),
            reveal(those()),
            with_saved_count(
                &Amount::ManaValue(Objects::Those),
                &sequence(&[
                    modify(
                        Objects::TriggeredOn,
                        &[Modification::plus_pt_by(&Amount::Carried, &Amount::Carried)],
                        Duration::EndOfTurn,
                    ),
                    Effect::LoseLife {
                        player: you(),
                        amount: Amount::Carried,
                    },
                ]),
            ),
        ])),
        Ability::equip_for(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
    ])
    .card();
