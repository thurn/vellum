// Generated from the card store by `just card header`: notes go below the end marker.
//! Guile {3}{U}{U}{U}
//! Creature — Elemental Incarnation, 6/6
//!
//! This creature can't be blocked except by three or more creatures.
//! If a spell or ability you control would counter a spell, instead exile that spell and you may
//! play that card without paying its mana cost.
//! When Guile is put into a graveyard from anywhere, shuffle it into its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Guile
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtLeast(3))),
        Ability::replacing(&Replacement::COUNTERED_TO_EXILE),
        Ability::triggered(&Trigger::put_into_graveyard(Players::EachPlayer, None))
            .in_graveyard()
            .effect(&shuffle_into(owner_of(Objects::This), Objects::This)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GUILE: &str = Card::Guile;
    const BEARS: &str = Card::GrizzlyBears;

    /// Player 1's turn, in which player 1 casts Grizzly Bears or another spell that player 0
    /// answers with Guile on the battlefield.
    const fn answered(title: &'static str) -> Scenario {
        Scenario::new(title)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .hand(P1, &[BEARS])
    }

    pub const SCENARIOS: &[Scenario] = &[
        answered("The countered creature spell is exiled and cast by Guile's controller")
            .battlefield(P0, &[GUILE, Card::Island, Card::Island])
            .hand(P0, &[Card::Counterspell])
            .actions(&[
                THEM.casts(BEARS),
                ME.casts(Card::Counterspell),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                THEM.has(Zone::Graveyard, BEARS, 0),
                ME.has(Zone::Graveyard, Card::Counterspell, 1),
            ]),
        answered("A countered spell that Guile's controller does not cast stays exiled")
            .battlefield(P0, &[GUILE, Card::Island, Card::Island])
            .hand(P0, &[Card::Counterspell])
            .actions(&[
                THEM.casts(BEARS),
                ME.casts(Card::Counterspell),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                stack(0),
                THEM.has(Zone::Exile, BEARS, 1),
                THEM.has(Zone::Graveyard, BEARS, 0),
            ]),
        // The spell would not be countered, so nothing replaces that.
        answered("A spell that can't be countered resolves for its caster")
            .interaction(&[Card::GaeasHerald])
            .battlefield(P0, &[GUILE, Card::Island, Card::Island])
            .hand(P0, &[Card::Counterspell])
            .battlefield(P1, &[Card::GaeasHerald, Card::Forest, Card::Forest])
            .actions(&[
                THEM.casts(BEARS),
                ME.casts(Card::Counterspell),
                Resolve,
                THEM.controls(BEARS, 1),
            ]),
        // Shiko's controller casts a copy of the Lightning Bolt it exiles. The countered copy is
        // exiled and ceases to exist, so there is no card to play.
        answered("A countered copy of a spell offers nothing")
            .interaction(&[Card::LightningBolt, Card::ShikoParagonOfTheWay])
            .battlefield(P0, &[GUILE, Card::Island, Card::Island])
            .hand(P0, &[Card::Counterspell])
            .battlefield(
                P1,
                &[
                    Card::Mountain,
                    Card::Island,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P1, &[Card::ShikoParagonOfTheWay])
            .graveyard(P1, &[Card::LightningBolt])
            .actions(&[
                THEM.casts(Card::ShikoParagonOfTheWay),
                Resolve,
                Resolve,
                THEM.chooses(DecisionKind::CastOffer, Card::LightningBolt),
                THEM.targets_player(ME),
                ME.casts(Card::Counterspell),
                stack(0),
                THEM.has(Zone::Exile, Card::LightningBolt, 1),
                ME.life(20),
            ]),
        // "If a spell or ability you control": the other player's does what it says.
        answered("Guile does nothing for the other player's Counterspell")
            .hand(P0, &[Card::Shock])
            .interaction(&[Card::Shock])
            .battlefield(P1, &[Card::Island, Card::Island])
            .battlefield(P0, &[GUILE, Card::Mountain])
            .hand(P1, &[Card::Counterspell])
            .actions(&[
                ME.casts(Card::Shock),
                ME.targets_player(THEM),
                THEM.casts(Card::Counterspell),
                Resolve,
                ME.has(Zone::Graveyard, Card::Shock, 1),
                THEM.life(20),
            ]),
        // The spell was never countered, so Baral does not trigger, and a spell countered only
        // if its controller does not pay is replaced too.
        answered("Mana Leak exiles the spell for Guile and counts as countering nothing")
            .interaction(&[Card::ManaLeak, Card::BaralChiefOfCompliance])
            .battlefield(
                P0,
                &[
                    GUILE,
                    Card::BaralChiefOfCompliance,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::ManaLeak])
            .actions(&[
                THEM.casts(BEARS),
                ME.casts(Card::ManaLeak),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                THEM.has(Zone::Exile, BEARS, 1),
                stack(0),
            ]),
        // The rest of what countered the spell is carried out after the card is played.
        answered("Swan Song still gives the spell's controller a Bird")
            .interaction(&[Card::SwanSong, Card::LightningBolt])
            .battlefield(P0, &[GUILE, Card::Island])
            .hand(P0, &[Card::SwanSong])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets_player(ME),
                ME.casts(Card::SwanSong),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::LightningBolt),
                ME.targets_player(THEM),
                THEM.has_cards(Zone::Battlefield, 2),
                Resolve,
                THEM.life(17),
                ME.life(20),
            ]),
        Scenario::new("Guile destroyed is shuffled into its owner's library")
            .interaction(&[Card::GetLost])
            .battlefield(P1, &[GUILE])
            .hand(P0, &[Card::GetLost])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(Card::GetLost),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, GUILE, 0),
                THEM.has(Zone::Library, GUILE, 1),
            ]),
        // Two creatures can't block Guile, so nobody is asked to.
        Scenario::new("Two creatures can't block Guile")
            .battlefield(P0, &[GUILE])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GUILE),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(14),
            ]),
        Scenario::new("Three creatures block Guile together")
            .battlefield(P0, &[GUILE])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature, Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GUILE),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                // Two can't block it alone, so the third is not asked for.
                ME.chooses(DecisionKind::DamageDivision, Prop::Vanilla),
                THEM.life(20),
            ]),
    ];
}
