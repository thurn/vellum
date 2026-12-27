// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawnsire of Ulamog {10}
//! Creature — Eldrazi, 7/11
//!
//! Annihilator 1 (Whenever this creature attacks, defending player sacrifices a permanent of their
//! choice.)
//! {4}: Create two 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token:
//! Add {C}."
//! {20}: Cast any number of Eldrazi spells from among cards you own outside the game without paying
//! their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::SpawnsireOfUlamog
    .abilities(&[
        Ability::annihilator(1),
        Ability::activated(Cost::mana(mana("{4}"))).effect(&create_tokens(
            you(),
            &ELDRAZI_SPAWN,
            2,
        )),
        Ability::activated(Cost::mana(mana("{20}"))).effect(&Effect::Bring(
            Bring::CastAnyNumberFromOutsideFree {
                filter: &Filter::Subtype(Subtype::Eldrazi),
            },
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPAWNSIRE: &str = Card::SpawnsireOfUlamog;
    const CRUSHER: &str = Card::UlamogsCrusher;
    const ARTISAN: &str = Card::ArtisanOfKozilek;
    const INVASION: &str = Card::SkitteringInvasion;
    /// The place of "{20}: Cast any number of Eldrazi spells" among the abilities.
    const CAST: u8 = 2;

    const BASE: Scenario = Scenario::setup()
        .interaction(&[CRUSHER])
        .permanents(P0, &[Permanent::new(SPAWNSIRE)])
        .battlefield(P0, &[Card::Island; 20]);

    pub const SCENARIOS: &[Scenario] = &[
        // The abilities that trigger as the spells are cast wait until the ability has resolved.
        BASE.titled("cast a sorcery and a creature free in any order, and leave the rest outside")
            .interaction(&[CRUSHER, ARTISAN, INVASION])
            .battlefield(P0, &[Card::Island; 24])
            .sideboard(P0, &[CRUSHER, ARTISAN, INVASION, Prop::Vanilla])
            .graveyard(P0, &[Prop::Flier])
            .actions(&[
                ME.activates(SPAWNSIRE, CAST),
                ME.tapped(Card::Island, 20),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, ARTISAN),
                ME.chooses(DecisionKind::CastOffer, INVASION),
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                stack(3),
                Resolve,
                ME.yes(),
                ME.controls(Prop::Flier, 1),
                Resolve,
                ME.controls("Eldrazi Spawn Token", 5),
                Resolve,
                ME.controls(ARTISAN, 1),
                ME.controls(CRUSHER, 0),
            ]),
        BASE.titled("each of two copies of one card is cast once")
            .sideboard(P0, &[CRUSHER, CRUSHER])
            .actions(&[
                ME.activates(SPAWNSIRE, CAST),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, CRUSHER),
                ME.chooses(DecisionKind::CastOffer, CRUSHER),
                stack(2),
                Resolve,
                Resolve,
                ME.controls(CRUSHER, 2),
            ]),
        BASE.titled("a card in exile is never offered, so nothing is asked")
            .sideboard(P0, &[Prop::Vanilla])
            .exile(P0, &[CRUSHER])
            .actions(&[
                ME.activates(SPAWNSIRE, CAST),
                Resolve,
                stack(0),
                ME.has(Zone::Exile, CRUSHER, 1),
            ]),
        BASE.titled("Rule of Law lets you cast one spell this way")
            .interaction(&[CRUSHER, Card::RuleOfLaw])
            .permanents(P1, &[Permanent::new(Card::RuleOfLaw)])
            .sideboard(P0, &[CRUSHER, CRUSHER])
            .actions(&[
                ME.activates(SPAWNSIRE, CAST),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, CRUSHER),
                stack(1),
                Resolve,
                ME.controls(CRUSHER, 1),
            ]),
        BASE.titled("X is 0 in a spell cast from outside the game")
            .interaction(&[Card::EndlessOne])
            .sideboard(P0, &[Card::EndlessOne])
            .actions(&[
                ME.activates(SPAWNSIRE, CAST),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::EndlessOne),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, Card::EndlessOne, 1),
            ]),
        BASE.titled("a whole sideboard of Eldrazi is offered")
            .sideboard(P0, &[CRUSHER; 15])
            .actions(&[
                ME.activates(SPAWNSIRE, CAST),
                Resolve,
                // Alike cards are one choice, beside casting none.
                ME.deciding(DecisionKind::CastOffer, 2),
                ME.chooses(DecisionKind::CastOffer, CRUSHER),
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                Resolve,
                ME.controls(CRUSHER, 1),
            ]),
        // See CR 724.4: only the card's owner sees what they own outside the game.
        BASE.titled("a player who controls your turn casts nothing of yours from outside the game")
            .interaction(&[CRUSHER, Card::Mindslaver])
            .permanents(P0, &[Permanent::new(Card::Mindslaver)])
            .battlefield(P0, &[Card::Island; 4])
            .permanents(P1, &[Permanent::new(SPAWNSIRE)])
            .battlefield(P1, &[Card::Island; 20])
            .sideboard(P1, &[CRUSHER])
            .library(P1, &[Card::Island; 2])
            .actions(&[
                ME.activates(Card::Mindslaver, 0),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                ME.activates(SPAWNSIRE, CAST),
                Resolve,
                stack(0),
                THEM.controls(CRUSHER, 0),
            ]),
    ];
}
