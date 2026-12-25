// Generated from the card store by `just card header`: notes go below the end marker.
//! Rona, Herald of Invasion {1}{U}
//! Legendary Creature — Human Wizard, 1/3
//!
//! Whenever you cast a legendary spell, untap Rona.
//! {T}: Draw a card, then discard a card.
//! {5}{B/P}: Transform Rona. Activate only as a sorcery. ({B/P} can be paid with either {B} or 2
//! life.)
//!
//! Rona, Tolarian Obliterator
//! Legendary Creature — Phyrexian Wizard, 5/5
//!
//! Trample
//! Whenever a source deals damage to Rona, that source's controller exiles a card from their hand
//! at random. If it's a land card, you may put it onto the battlefield under your control.
//! Otherwise, you may cast it without paying its mana cost.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RonaHeraldOfInvasion,
    PrintedShape::RonaHeraldOfInvasion,
    &[
        Printed::RonaHeraldOfInvasion.abilities(&[
            Ability::triggered(&Trigger::casts(
                Players::You,
                Filter::Supertypes(Supertypes::LEGENDARY),
            ))
            .effect(&Effect::Untap(this())),
            Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
            Ability::activated(Cost::mana(mana("{5}{B/P}")))
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
        Printed::RonaTolarianObliterator
            .keywords(Keywords::TRAMPLE)
            .abilities(
                &[Ability::triggered(&Trigger::is_dealt_damage_by_each_source(
                    vellum_card::Subject::This,
                    false,
                ))
                .effect(&sequence(&[
                    choose_at_random(cards_in(
                        Zone::Hand,
                        &Players::ControllerOf(Objects::TriggeredOn),
                        Filter::Any,
                    )),
                    exile(those()),
                    if_else(
                        Condition::Is(those(), Filter::Types(Types::LAND)),
                        &may(
                            you(),
                            &put_onto_battlefield(&PutOnto {
                                objects: those(),
                                under: Some(Players::You),
                                tapped: false,
                                linked: false,
                                attacking: None,
                                counters: &[],
                                changed: &[],
                                attacking_if: None,
                                counters_if: None,
                            }),
                        ),
                        &may_cast_free(you(), those()),
                    ),
                ]))],
            ),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RONA: &str = Card::RonaHeraldOfInvasion;
    const OBLITERATOR: &str = "Rona, Tolarian Obliterator";
    const SHOCK: &str = Card::Shock;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Rona takes a land exiled from the damage source's controller's hand")
            .interaction(&[SHOCK])
            .permanents(P0, &[Permanent::new(RONA).transformed()])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[SHOCK, Card::Forest])
            .actions(&[
                THEM.casts(SHOCK),
                THEM.targets(OBLITERATOR),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(Card::Forest, 1),
                THEM.has(Zone::Hand, Card::Forest, 0),
            ]),
        Scenario::new("Rona casts a nonland card exiled from the source's controller's hand")
            .interaction(&[SHOCK])
            .permanents(P0, &[Permanent::new(RONA).transformed()])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[SHOCK, Prop::Vanilla])
            .actions(&[
                THEM.casts(SHOCK),
                THEM.targets(OBLITERATOR),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("Rona exiles from the hand of whoever controlled a stolen source")
            .at(2, P1, TurnStep::PrecombatMain)
            .interaction(&[Card::TraitorousInstinct, Card::MoggFanatic])
            .permanents(P0, &[Permanent::new(RONA).transformed()])
            .battlefield(P0, &[Card::MoggFanatic])
            .battlefield(P1, &[Card::Mountain; 4])
            .hand(P0, &[Card::Plains])
            .hand(P1, &[Card::TraitorousInstinct, Card::Forest])
            .actions(&[
                THEM.casts(Card::TraitorousInstinct),
                THEM.targets(Card::MoggFanatic),
                Resolve,
                THEM.activates(Card::MoggFanatic, 0),
                THEM.targets(OBLITERATOR),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(Card::Forest, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
    ];
}
