// Generated from the card store by `just card header`: notes go below the end marker.
//! Emeria Shepherd {5}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! Landfall — Whenever a land you control enters, you may return target nonland permanent card from
//! your graveyard to your hand. If that land is a Plains, you may return that nonland permanent
//! card to the battlefield instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

static TO_BATTLEFIELD: Effect = return_to_battlefield(target());
static TO_HAND: Effect = return_to_hand(target());
/// One "may", then the destination: the battlefield is offered only for a Plains, and the card
/// goes to hand if that is declined.
static RETURN: Effect = sequence(&[
    if_then(
        Condition::Is(that_card(), Filter::Subtype(Subtype::Plains)),
        &may(Players::You, &TO_BATTLEFIELD),
    ),
    if_then(Condition::Not(&Condition::Did), &TO_HAND),
]);

pub static CARD: CardDef = Printed::EmeriaShepherd
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&LAND_YOU_CONTROL_ENTERS)
        .landfall()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&may(Players::You, &RETURN))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Land))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BASE: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::EmeriaShepherd])
        .graveyard(P0, &[Prop::Vanilla, Prop::Flier]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Emeria Shepherd: a Plains may return the card to the battlefield")
            .hand(P0, &[Card::Plains])
            .actions(&[
                ME.plays(Card::Plains),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.yes(),
                ME.yes(),
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Hand, Prop::Vanilla, 0),
            ]),
        BASE.titled("Emeria Shepherd: a Plains still allows the card to go to hand")
            .hand(P0, &[Card::Plains])
            .actions(&[
                ME.plays(Card::Plains),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.yes(),
                ME.no(),
                ME.controls(Prop::Vanilla, 0),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
        BASE.titled("Emeria Shepherd: a Plains allows neither")
            .hand(P0, &[Card::Plains])
            .actions(&[
                ME.plays(Card::Plains),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        BASE.titled("Emeria Shepherd: another land only returns the card to hand")
            .hand(P0, &[Card::Island])
            .actions(&[
                ME.plays(Card::Island),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.yes(),
                ME.controls(Prop::Vanilla, 0),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
    ];
}
