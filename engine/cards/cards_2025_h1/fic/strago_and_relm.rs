// Generated from the card store by `just card header`: notes go below the end marker.
//! Strago and Relm {2}{R}
//! Legendary Creature — Human Wizard, 1/3
//!
//! Sketch and Lore — {2}{R}, {T}: Target opponent exiles cards from the top of their library until
//! they exile an instant, sorcery, or creature card. You may cast that card without paying its mana
//! cost. If you cast a creature spell this way, it gains haste and "At the beginning of the end
//! step, sacrifice this creature." Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StragoAndRelm
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&Effect::ExileUntil {
                player: target_player(),
                matching: ExileMatch::Card {
                    filter: Filter::Types(
                        Types::INSTANT.union(Types::SORCERY).union(Types::CREATURE),
                    ),
                    below: None,
                },
                when_found: &sequence(&[
                    may_cast_free(you(), those()),
                    if_then(
                        Condition::Is(those(), Filter::Types(Types::CREATURE)),
                        &modify(
                            those(),
                            &[
                                Modification::AddKeywords(Keywords::HASTE),
                                Modification::grant(0),
                            ],
                            Duration::Indefinite,
                        ),
                    ),
                ]),
            })
            .as_a_sorcery(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Sketch and Lore")])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STRAGO: &str = Card::StragoAndRelm;
    const BEAR: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Strago and Relm casts a creature free with haste and end-step sacrifice",
            )
            .battlefield(
                P0,
                &[Card::Mountain, Card::Mountain, Card::Mountain, STRAGO],
            )
            .library(P1, &[Card::Forest, BEAR])
            .actions(&[
                ME.activates(STRAGO, 0),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BEAR),
                Resolve,
                ME.controls(BEAR, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(BEAR, 0),
                THEM.has(Zone::Graveyard, BEAR, 1),
            ]),
        ];
}
