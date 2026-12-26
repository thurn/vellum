// Generated from the card store by `just card header`: notes go below the end marker.
//! Tergrid, God of Fright {3}{B}{B}
//! Legendary Creature — God, 4/5
//!
//! Menace
//! Whenever an opponent sacrifices a nontoken permanent or discards a permanent card, you may put
//! that card from a graveyard onto the battlefield under your control.
//!
//! Tergrid's Lantern {3}{B}
//! Legendary Artifact
//!
//! {T}: Target player loses 3 life unless they sacrifice a nonland permanent of their choice or
//! discard a card.
//! {3}{B}: Untap Tergrid's Lantern.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(nonland())];
static DISCARD: [CostPart; 1] = [CostPart::discard(Filter::Any)];
static EITHER: [Cost; 2] = [Cost::of_parts(&SACRIFICE), Cost::of_parts(&DISCARD)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];
static LOSE: Effect = lose_life(target_player(), 3);
static DISCARDS_A_PERMANENT: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Discards,
    vellum_card::Subject::A(Filter::Types(Types::PERMANENT)),
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = card_with_shape(
    Card::TergridGodOfFright,
    PrintedShape::TergridGodOfFright,
    &[
        Printed::TergridGodOfFright
            .keywords(Keywords::MENACE)
            .abilities(&[Ability::triggered(
                &const {
                    Trigger::sacrifices(
                        Players::EachOpponent,
                        vellum_card::Subject::A(Filter::All(&[
                            Filter::Types(Types::PERMANENT),
                            Filter::Not(&Filter::Token),
                        ])),
                    )
                    .also(&DISCARDS_A_PERMANENT)
                },
            )
            .effect(&may(
                you(),
                &put_onto_battlefield(&PutOnto {
                    under: Some(you()),
                    ..onto_battlefield(Objects::TriggeredOnIn(Zone::Graveyard))
                }),
            ))]),
        Printed::TergridsLantern.abilities(&[
            Ability::activated(Cost::TAP)
                .target(&TargetSpec::player())
                .effect(&Effect::Unless {
                    effect: &LOSE,
                    player: target_player(),
                    cost: Cost::of_parts(&EITHER_PART),
                }),
            Ability::activated(Cost::mana(mana("{3}{B}"))).effect(&Effect::Untap(this())),
        ]),
    ],
);
