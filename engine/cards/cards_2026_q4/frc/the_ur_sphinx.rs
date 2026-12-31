// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ur-Sphinx {6}{W}{U}{B}
//! Legendary Creature — Sphinx Avatar, 10/10
//!
//! Eminence — As long as The Ur-Sphinx is in the command zone or on the battlefield, other Sphinx
//! spells you cast cost {1} less to cast.
//! Flying
//! Whenever one or more Sphinxes you control attack, each player mills that many cards. For each
//! player, you may cast a card that player milled this way without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A card that player milled this way", wherever it was put ([`Objects::Milled`]).
const THEIRS: Objects = matching(&Objects::Milled, Filter::Owned(&Players::ThatPlayer));

pub static CARD: CardDef = Printed::TheUrSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Sphinx),
            SpellCost::Less(1),
        ))
        .eminence(),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::Subtype(Subtype::Sphinx),
            Declared::ANY,
        ))
        .effect(&sequence(&[
            Effect::Mill {
                player: Players::EachPlayer,
                count: carried(),
            },
            for_each_player(Players::EachPlayer, &may_cast_free(you(), THEIRS)),
        ])),
    ])
    .wordings(&[Wording::of(0).before_keywords()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const UR_SPHINX: &str = Card::TheUrSphinx;
    const OTHER_SPHINX: &str = Card::ConundrumSphinx;
    const ISLAND: &str = Card::Island;
    const THEIRS: &str = Prop::Vanilla;

    /// A Commander game in P0's first main phase, with The Ur-Sphinx in P0's command zone.
    const COMMANDED: Scenario = Scenario::new("commanded")
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[UR_SPHINX])
        .command_zone(P1, &[THEIRS]);

    pub const SCENARIOS: &[Scenario] = &[
        COMMANDED
            .titled("The Ur-Sphinx makes another Sphinx cheaper from the command zone")
            .interaction(&[OTHER_SPHINX])
            .hand(P0, &[OTHER_SPHINX])
            .battlefield(P0, &[ISLAND; 5])
            .actions(&[
                ME.casts(OTHER_SPHINX),
                ME.tapped(ISLAND, 3),
                Resolve,
                ME.controls(OTHER_SPHINX, 1),
            ]),
        // Its cost is found while it is on the stack (see CR 601.2a and see CR 601.2f), where its
        // ability doesn't work.
        COMMANDED
            .titled("The Ur-Sphinx doesn't make itself cheaper from the command zone")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Swamp,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                    ISLAND,
                ],
            )
            .actions(&[
                ME.casts(UR_SPHINX),
                ME.tapped(ISLAND, 7),
                ME.tapped(Card::Plains, 1),
                ME.tapped(Card::Swamp, 1),
            ]),
        COMMANDED
            .titled("an opponent's commander doesn't make your Sphinx cheaper")
            .command_zone(P0, &[THEIRS])
            .command_zone(P1, &[UR_SPHINX])
            .interaction(&[OTHER_SPHINX])
            .hand(P0, &[OTHER_SPHINX])
            .battlefield(P0, &[ISLAND; 5])
            .actions(&[ME.casts(OTHER_SPHINX), ME.tapped(ISLAND, 4)]),
        Scenario::new("The Ur-Sphinx makes another Sphinx cheaper from the battlefield")
            .at(1, P0, TurnStep::PrecombatMain)
            .interaction(&[OTHER_SPHINX])
            .hand(P0, &[OTHER_SPHINX])
            .battlefield(P0, &[UR_SPHINX, ISLAND, ISLAND, ISLAND, ISLAND])
            .actions(&[ME.casts(OTHER_SPHINX), ME.tapped(ISLAND, 3)]),
        // A card is offered for each of the three players in turn, and one may be declined.
        Scenario::new("The Ur-Sphinx offers a card of each of three players")
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .command_zone(P0, &[THEIRS])
            .command_zone(P1, &[THEIRS])
            .command_zone(P2, &[THEIRS])
            .battlefield(P0, &[UR_SPHINX])
            .library(P0, &[Prop::GreenCreature, ISLAND])
            .library(P1, &[THEIRS, ISLAND])
            .library(P2, &[Prop::Flier, ISLAND])
            .actions(&[
                ME.attacks_with(UR_SPHINX),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::GreenCreature),
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.chooses(DecisionKind::CastOffer, Prop::Flier),
                Resolve,
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                ME.controls(Prop::Flier, 1),
                THEM.has(Zone::Graveyard, THEIRS, 1),
            ]),
        Scenario::new("The Ur-Sphinx casts a card that each player milled")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[UR_SPHINX])
            .library(P0, &[Prop::GreenCreature, ISLAND])
            .library(P1, &[THEIRS, ISLAND])
            .actions(&[
                ME.attacks_with(UR_SPHINX),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::GreenCreature),
                ME.chooses(DecisionKind::CastOffer, THEIRS),
                Resolve,
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                ME.controls(THEIRS, 1),
            ]),
    ];
}
