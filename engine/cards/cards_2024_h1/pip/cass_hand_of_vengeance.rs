// Generated from the card store by `just card header`: notes go below the end marker.
//! Cass, Hand of Vengeance {2}{R}{W}
//! Legendary Creature — Human Ranger, 4/3
//!
//! Vigilance
//! Whenever Cass or another creature you control dies, if it was enchanted or equipped, return any
//! number of Aura cards that were attached to it from your graveyard to the battlefield attached to
//! target creature, then attach any number of Equipment that were attached to it to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const WAS_ATTACHED: Filter = Filter::AttachedTo(&Objects::TriggeredOn);
const HOST: Objects = target();

pub static CARD: CardDef = Printed::CassHandOfVengeance
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        Subject::ThisOr(creature_you_control()),
    ))
    .only_if(&Condition::Is(
        Objects::TriggeredOn,
        Filter::AnyOf(&[Filter::Enchanted { ours: false }, Filter::Equipped]),
    ))
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        choose_any_number(
            you(),
            cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::All(&[
                    Filter::Subtype(Subtype::Aura),
                    WAS_ATTACHED,
                    could_enchant(&HOST),
                ]),
            ),
            Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
        ),
        put_onto_attached(&onto_battlefield(those()), &Filter::OneOf(&HOST)),
        choose_any_number(
            you(),
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                WAS_ATTACHED,
            ])),
            Prompt::new(Purpose::AttachEach),
        ),
        attach(those(), HOST),
    ]))])
    .card();
