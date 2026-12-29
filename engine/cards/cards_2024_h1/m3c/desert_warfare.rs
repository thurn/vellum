// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert Warfare {3}{G}
//! Enchantment
//!
//! Whenever you sacrifice a Desert and whenever a Desert card is put into your graveyard from your
//! hand or library, put that card onto the battlefield under your control at the beginning of your
//! next end step.
//! At the beginning of combat on your turn, if you control five or more Deserts, create that many
//! 1/1 red, green, and white Sand Warrior creature tokens. They gain haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
// Token printings as made by: Desert Warfare
static SAND_WARRIOR: CardDef = Token::SandWarriorToken.card();

const DESERT: Filter = Filter::Subtype(Subtype::Desert);

/// "Whenever you sacrifice a Desert and whenever a Desert card is put into your graveyard from
/// your hand or library": one ability with two events.
const FROM_HAND_OR_LIBRARY: Trigger = Trigger::put_into_graveyard_from(
    ZoneSet::HAND.union(ZoneSet::LIBRARY),
    vellum_card::Subject::A(DESERT),
)
.whose(Players::You);
const DESERT_LOST: Trigger =
    Trigger::sacrifices(Players::You, vellum_card::Subject::A(DESERT)).also(&FROM_HAND_OR_LIBRARY);

const DESERTS: Objects = permanents(Filter::All(&[DESERT, yours()]));

pub static CARD: CardDef = Printed::DesertWarfare
    .abilities(&[
        Ability::triggered(&DESERT_LOST)
            .effect(&delay_with(1, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next()).effect(
            &put_onto_battlefield(&PutOnto {
                under: Some(you()),
                ..onto_battlefield(carried_object())
            }),
        ),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&DESERTS),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ))
            .effect(&sequence(&[
                create_tokens_arriving(
                    you(),
                    &SAND_WARRIOR,
                    Amount::Count(&DESERTS),
                    Arrival::NONE,
                ),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
            ])),
    ])
    .card()
    .creating(&[&SAND_WARRIOR]);
