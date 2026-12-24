// Generated from the card store by `just card header`: notes go below the end marker.
//! Unwilling Vessel {2}{U}
//! Creature — Human Wizard, 3/2
//!
//! Vigilance
//! Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room, put a
//! possession counter on this creature.
//! When this creature dies, create an X/X blue Spirit creature token with flying, where X is the
//! number of counters on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static SPIRIT: CardDef = Token::SpiritTokenUXX
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::sized_by_x()])
    .card();

static COUNTED_SPIRIT: SizedTokens = SizedTokens {
    player: Players::You,
    token: &SPIRIT,
    count: Amount::Fixed(1),
    size: Amount::AllCounters(&Objects::This),
};

static EERIE: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
)
.also(&Trigger::fully_unlocks_room(Players::You));

pub static CARD: CardDef = Printed::UnwillingVessel
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&EERIE).effect(&add_counters(this(), CounterKind::Possession, 1)),
        Ability::triggered(&Trigger::DIES).effect(&Effect::CreateSizedTokens(&COUNTED_SPIRIT)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Eerie")])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VESSEL: &str = Card::UnwillingVessel;
    const SPIRIT_TOKEN: &str = "Spirit Token";

    pub const SCENARIOS: &[Scenario] = &[
        // X counts the counters the Vessel had as it last existed on the battlefield.
        Scenario::new("the Spirit has the size of the counters the dead Vessel had")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain])
            .permanents(
                P0,
                &[Permanent::new(VESSEL).counters(CounterKind::Possession, 2)],
            )
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(VESSEL),
                Resolve,
                Resolve,
                ME.controls(SPIRIT_TOKEN, 1),
                ME.token_pt(SPIRIT_TOKEN, 2, 2),
            ]),
    ];
}
