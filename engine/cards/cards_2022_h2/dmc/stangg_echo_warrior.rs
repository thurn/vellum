// Generated from the card store by `just card header`: notes go below the end marker.
//! Stangg, Echo Warrior {2}{R}{G}
//! Legendary Creature — Human Warrior, 3/4
//!
//! Whenever Stangg attacks, create Stangg Twin, a legendary 3/4 red and green Human Warrior
//! creature token. It enters tapped and attacking. For each Aura and Equipment attached to Stangg,
//! create a token that's a copy of it attached to Stangg Twin. Sacrifice all tokens created this
//! way at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static TWIN: CardDef = Token::StanggTwin.card();

/// "Each Aura and Equipment attached to Stangg".
static ATTACHMENTS: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Aura),
            Filter::Subtype(Subtype::Equipment),
        ]),
        Filter::AttachedTo(&Objects::TriggeredOn),
    ]),
};

/// "Attached to Stangg Twin", and not to another token that a replacement effect created with it.
static ONTO_TWIN: Arrival = Arrival::attached_to(&CREATED_TWIN);
static CREATED_TWIN: Objects = Objects::Matching(&Objects::Those, Filter::Named(TWIN.name));

pub static CARD: CardDef = Printed::StanggEchoWarrior
    .abilities(&[
        whenever_attacks(&sequence(&[
            create_attacking_tokens(Players::You, &TWIN, 1, Players::EachOpponent),
            create_copies_arriving(you(), ATTACHMENTS, Amount::Fixed(1), None, &ONTO_TWIN),
            delay_with(1, Objects::CreatedThisWay),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&TWIN]);
