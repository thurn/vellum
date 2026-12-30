// Generated from the card store by `just card header`: notes go below the end marker.
//! Next of Kin {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, you may put a creature card you own with lesser mana value from
//! your hand or from the command zone onto the battlefield. If you do, return this card to the
//! battlefield attached to that creature at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature card you own with lesser mana value from your hand or from the command zone".
const LESSER: Objects = matching(
    &Objects::CardsIn {
        players: &Players::You,
        zones: &[Zone::Hand, Zone::Command],
    },
    Filter::All(&[
        creature(),
        Filter::stat(
            Stat::ManaValue,
            Comparison::LessThan,
            StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
        ),
    ]),
);

pub static CARD: CardDef = Printed::NextOfKin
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
            Effect::Choose {
                player: you(),
                among: LESSER,
                prompt: Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
                optional: true,
                hidden: false,
            },
            put_onto_battlefield(&onto_battlefield(those())),
            if_then(if_you_do(), &delay_with(2, those())),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_attached(
                &onto_battlefield_under(this_card_in_graveyard(), you()),
                &Filter::OneOf(&carried_object()),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KIN: &str = Card::NextOfKin;
    const DREADMAW: &str = Card::ColossalDreadmaw;
    const BEAR: &str = Prop::GreenCreature;
    const REKI: &str = Card::RekiTheHistoryOfKamigawa;
    const URZA: &str = Card::UrzaLordHighArtificer;
    const DOWNFALL: &str = Card::HerosDownfall;
    const LANDS: &[&str] = &[
        DREADMAW,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Next of Kin brings a smaller creature and returns attached to it")
            .interaction(&[DREADMAW, DOWNFALL])
            .hand(P0, &[KIN, DOWNFALL, BEAR])
            .battlefield(P0, LANDS)
            .actions(&[
                ME.casts(KIN),
                Resolve,
                ME.casts(DOWNFALL),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(BEAR, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(KIN, 1),
            ]),
        Scenario::new("Next of Kin may put a commander from the command zone")
            .interaction(&[DREADMAW, DOWNFALL, REKI, URZA])
            .format(GameFormat::Commander)
            .command_zone(P0, &[REKI])
            .command_zone(P1, &[URZA])
            .hand(P0, &[KIN, DOWNFALL])
            .battlefield(P0, LANDS)
            .actions(&[
                ME.casts(KIN),
                Resolve,
                ME.casts(DOWNFALL),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(REKI, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(KIN, 1),
            ]),
    ];
}
