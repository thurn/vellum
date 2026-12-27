// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Immortality {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, return that card to the battlefield under its owner's control.
//! Return this card to the battlefield attached to that creature at the beginning of the next end
//! step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfImmortality
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            put_onto_battlefield(&onto_battlefield(that_card())),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_attached(
                &onto_battlefield_under(this_card_in_graveyard(), you()),
                &Filter::OneOf(&carried_object()),
            ),
        ),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIFT: &str = Card::GiftOfImmortality;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Gift of Immortality returns the creature, then itself at the end step")
            .interaction(&[Card::HerosDownfall])
            .hand(P0, &[GIFT, Card::HerosDownfall])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(GIFT),
                Resolve,
                ME.casts(Card::HerosDownfall),
                Resolve,
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, GIFT, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(GIFT, 1),
            ]),
        // The creature returns to its owner, and the Aura to the player who cast it.
        Scenario::new("Gift of Immortality returns an opponent's creature to that opponent")
            .interaction(&[Card::HerosDownfall])
            .hand(P0, &[GIFT, Card::HerosDownfall])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(GIFT),
                Resolve,
                ME.casts(Card::HerosDownfall),
                Resolve,
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(GIFT, 1),
            ]),
        // The creature that returned dies again before the end step, so the Aura has nothing to
        // enter attached to and stays where it is (CR 303.4i).
        Scenario::new("Gift of Immortality stays in the graveyard if the creature died again")
            .interaction(&[Card::HerosDownfall])
            .hand(P0, &[GIFT, Card::HerosDownfall, Card::HerosDownfall])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(GIFT),
                Resolve,
                ME.casts(Card::HerosDownfall),
                Resolve,
                Resolve,
                ME.casts(Card::HerosDownfall),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Graveyard, GIFT, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
