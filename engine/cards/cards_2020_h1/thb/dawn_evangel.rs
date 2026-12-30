// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawn Evangel {2}{W}
//! Enchantment Creature — Human Cleric, 2/3
//!
//! Whenever a creature dies, if an Aura you controlled was attached to it, return target creature
//! card with mana value 2 or less from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnEvangel
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(creature()),
            )
        },
    )
    .only_if(&Condition::Is(Objects::TriggeredOn, Filter::EnchantedByYou))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            mana_value_at_most(2),
        ]),
    ))
    .effect(&return_to_hand(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EVANGEL: &str = Card::DawnEvangel;
    const BEAR: &str = Prop::GreenCreature;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        // The Aura is in a graveyard before the ability resolves, and the ability still happens.
        Scenario::new("Dawn Evangel returns a creature card when a creature under your Aura dies")
            .interaction(&[Card::Pacifism, Card::Murder])
            .battlefield(
                P0,
                &[EVANGEL, Card::Plains, Card::Plains, SWAMP, SWAMP, SWAMP],
            )
            .battlefield(P1, &[BEAR])
            .hand(P0, &[Card::Pacifism, Card::Murder])
            .graveyard(P0, &[BEAR])
            .actions(&[
                ME.casts(Card::Pacifism),
                ME.targets(BEAR),
                Resolve,
                ME.casts(Card::Murder),
                ME.targets(BEAR),
                Resolve,
                ME.has(Zone::Graveyard, Card::Pacifism, 1),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, BEAR, 1),
            ]),
        Scenario::new("Dawn Evangel ignores a creature that died without an Aura")
            .interaction(&[Card::Murder])
            .battlefield(P0, &[EVANGEL, SWAMP, SWAMP, SWAMP])
            .battlefield(P1, &[BEAR])
            .hand(P0, &[Card::Murder])
            .graveyard(P0, &[BEAR])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(BEAR),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, BEAR, 1),
            ]),
        Scenario::new("Dawn Evangel ignores a creature under an opponent's Aura")
            .interaction(&[Card::HolyStrength, Card::Murder])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[EVANGEL, SWAMP, SWAMP, SWAMP])
            .battlefield(P1, &[BEAR, Card::Plains])
            .hand(P0, &[Card::Murder])
            .hand(P1, &[Card::HolyStrength])
            .graveyard(P0, &[BEAR])
            .actions(&[
                THEM.casts(Card::HolyStrength),
                THEM.targets(BEAR),
                Resolve,
                THEM.passes(),
                ME.casts(Card::Murder),
                ME.targets(BEAR),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, BEAR, 1),
            ]),
    ];
}
