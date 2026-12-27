// Generated from the card store by `just card header`: notes go below the end marker.
//! Invader Parasite {3}{R}{R}
//! Creature — Phyrexian Insect, 3/2
//!
//! Imprint — When this creature enters, exile target land.
//! Whenever a land an opponent controls with the same name as the exiled card enters, this creature
//! deals 2 damage to that player.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever a land an opponent controls with the same name as the exiled card enters".
const NAMESAKE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        land(),
        Filter::SameNameAs(&Objects::ExiledWithThis),
    ])),
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::InvaderParasite
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .imprint()
            .target(&TargetSpec::permanent(land()))
            .effect(&exile_linked(target())),
        Ability::triggered(&NAMESAKE_ENTERS).effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PARASITE: &str = Card::InvaderParasite;
    const ORRERY: &str = Card::VedalkenOrrery;
    const PLOTTER: &str = Card::VedalkenPlotter;
    const LANDS: &[&str] = &[Card::Mountain; 5];

    /// Casts the creature and exiles the opponent's Forest with it.
    const IMPRINT: [Action; 4] = [
        ME.casts(PARASITE),
        Resolve,
        ME.targets(Card::Forest),
        Resolve,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an opponent who plays a land named as the exiled one is dealt 2 damage")
            .battlefield(P0, LANDS)
            .hand(P0, &[PARASITE])
            .battlefield(P1, &[Card::Forest])
            .hand(P1, &[Card::Forest])
            .actions(&[
                IMPRINT[0],
                IMPRINT[1],
                IMPRINT[2],
                IMPRINT[3],
                THEM.has(Zone::Exile, Card::Forest, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.plays(Card::Forest),
                stack(1),
                Resolve,
                THEM.life(18),
                ME.life(20),
            ]),
        Scenario::new("an opponent's land with another name than the exiled one does nothing")
            .battlefield(P0, LANDS)
            .hand(P0, &[PARASITE])
            .battlefield(P1, &[Card::Forest])
            .hand(P1, &[Card::Island])
            .actions(&[
                IMPRINT[0],
                IMPRINT[1],
                IMPRINT[2],
                IMPRINT[3],
                advance_to(2, TurnStep::PrecombatMain),
                THEM.plays(Card::Island),
                stack(0),
                THEM.life(20),
            ]),
        Scenario::new("its controller's own land named as the exiled one does nothing")
            .battlefield(P0, LANDS)
            .hand(P0, &[PARASITE, Card::Forest])
            .battlefield(P1, &[Card::Forest])
            .actions(&[
                IMPRINT[0],
                IMPRINT[1],
                IMPRINT[2],
                IMPRINT[3],
                ME.plays(Card::Forest),
                stack(0),
                ME.life(20),
                THEM.life(20),
            ]),
        Scenario::new("the player who controlled the land as it entered is dealt the damage")
            .interaction(&[ORRERY, PLOTTER])
            .battlefield(
                P0,
                &[
                    ORRERY,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[PARASITE, PLOTTER])
            .battlefield(P1, &[Card::Forest])
            .hand(P1, &[Card::Forest])
            .actions(&[
                IMPRINT[0],
                IMPRINT[1],
                IMPRINT[2],
                IMPRINT[3],
                advance_to(2, TurnStep::PrecombatMain),
                THEM.plays(Card::Forest),
                ME.casts(PLOTTER),
                Resolve,
                ME.targets(Card::Island),
                Resolve,
                ME.controls(Card::Forest, 1),
                stack(1),
                Resolve,
                THEM.life(18),
                ME.life(20),
            ]),
    ];
}
