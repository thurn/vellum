// Generated from the card store by `just card header`: notes go below the end marker.
//! Scavenger's Talent {B}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! Whenever one or more creatures you control die, create a Food token. This ability triggers only
//! once each turn.
//! {1}{B}: Level 2
//! Whenever you sacrifice a permanent, target player mills two cards.
//! {2}{B}: Level 3
//! At the beginning of your end step, you may sacrifice three other nonland permanents. If you do,
//! return a creature card from your graveyard to the battlefield with a finality counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
use vellum_card::Subject;

static THREE_OTHERS: CostPart = CostPart::Chosen(
    CostAction::Sacrifice,
    Chosen {
        zone: Zone::Battlefield,
        filter: nonland(),
        other: true,
        measure: Measure::Count(3),
    },
);

static REANIMATE: PutOnto = PutOnto {
    objects: those(),
    under: Some(Players::You),
    tapped: false,
    linked: false,
    attacking: None,
    attacking_if: None,
    counters_if: None,
    counters: &[(CounterKind::Finality, Amount::Fixed(1))],
    changed: &[],
};

pub static CARD: CardDef = Printed::ScavengersTalent
    .abilities(&[
        Ability::triggered(
            &Trigger::of(TriggerEvent::Dies, Subject::A(creature_you_control())).batched(),
        )
        .effect(&create_tokens(you(), &FOOD, 1))
        .triggers_once_each_turn(),
        Ability::level(2, Cost::mana(mana("{1}{B}"))),
        Ability::triggered(&Trigger::sacrifices(Players::You, Subject::A(Filter::Any)))
            .at_class_level(2)
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Fixed(2),
            }),
        Ability::level(3, Cost::mana(mana("{2}{B}"))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .at_class_level(3)
            .effect(&sequence(&[
                Effect::MayPay {
                    player: you(),
                    cost: Cost::part(&THREE_OTHERS),
                },
                if_then(
                    Condition::Did,
                    &sequence(&[
                        choose(
                            you(),
                            cards_in(Zone::Graveyard, &Players::You, creature()),
                            Prompt::new(Purpose::Choose)
                                .places(Place::Battlefield, Place::None)
                                .most(1),
                        ),
                        put_onto_battlefield(&REANIMATE),
                    ]),
                ),
            ])),
    ])
    .card()
    .creating(&[&FOOD]);
