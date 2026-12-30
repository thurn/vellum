// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Artisan {2}{U}
//! Creature — Human Wizard, 0/3
//!
//! {2}{U}, {T}: Target player draws a card, then exiles a card from their hand. If a creature card
//! is exiled this way, that player creates a token that's a copy of that card.
//! When this creature leaves the battlefield, exile all tokens created with it at the beginning of
//! the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HAND: Objects = cards_in(Zone::Hand, &target_player(), Filter::Any);

pub static CARD: CardDef = Printed::ArcaneArtisan
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                draw(target_player(), 1),
                choose(
                    target_player(),
                    HAND,
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile(those()),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::CREATURE)),
                    &create_copy(target_player(), those()),
                ),
            ])),
        Ability::triggered(&Trigger::LEAVES).effect(&delay(2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &exile(permanents(Filter::All(&[
                Filter::Token,
                Filter::CreatedWithThis,
            ]))),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the token is exiled at the end step after Arcane Artisan leaves")
                .interaction(&[Card::LightningBolt])
                .battlefield(
                    P0,
                    &[
                        Card::ArcaneArtisan,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Prop::GreenCreature, Card::LightningBolt])
                .library(P0, &[Card::Island; 4])
                .at(3, P0, TurnStep::PrecombatMain)
                .actions(&[
                    ME.activates(Card::ArcaneArtisan, 0),
                    ME.targets_player(ME),
                    Resolve,
                    ME.picks(Prop::GreenCreature),
                    ME.controls(Prop::GreenCreature, 1),
                    ME.casts(Card::LightningBolt),
                    ME.targets(Card::ArcaneArtisan),
                    Resolve,
                    Resolve,
                    advance_to(3, TurnStep::End),
                    Resolve,
                    ME.controls(Prop::GreenCreature, 0),
                ]),
        ];
}
