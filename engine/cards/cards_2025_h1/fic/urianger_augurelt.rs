// Generated from the card store by `just card header`: notes go below the end marker.
//! Urianger Augurelt {W}{U}
//! Legendary Creature — Elf Advisor, 1/3
//!
//! Whenever you play a land from exile or cast a spell from exile, you gain 2 life.
//! Draw Arcanum — {T}: Look at the top card of your library. You may exile it face down.
//! Play Arcanum — {T}: Until end of turn, you may play cards exiled with Urianger Augurelt. Spells
//! you cast this way cost {2} less to cast.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may play cards exiled with Urianger Augurelt. Spells you cast this way cost {2} less to
/// cast."
static PLAY_ARCANUM: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::PlayExiledWithThisForLess(2),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::UriangerAugurelt
    .abilities(&[
        Ability::triggered(&const { Trigger::plays_from(Players::You, ZoneSet::EXILE) })
            .effect(&gain_life(you(), 2)),
        Ability::activated(Cost::TAP).effect(&sequence(&[
            look_at(you(), top_of_library(&you(), 1)),
            may(
                you(),
                &Effect::Keyword(&KeywordEffect::FaceDown(
                    FaceDownEffect::ExileFaceDownLinkedSeenBy {
                        cards: those(),
                        viewer: you(),
                    },
                )),
            ),
        ])),
        Ability::activated(Cost::TAP).effect(&Effect::ChangeRule {
            rule: &PLAY_ARCANUM,
            duration: Duration::EndOfTurn,
        }),
    ])
    .flavor_words(&[
        FlavorWord::new(1, "Draw Arcanum"),
        FlavorWord::new(2, "Play Arcanum"),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const URIANGER: &str = Card::UriangerAugurelt;
    const BEARS: &str = Prop::GreenCreature;
    const PLAYS: Action = ME.activates(URIANGER, 2);

    pub const SCENARIOS: &[Scenario] = &[
        // Grizzly Bears cost {1}{G}, and only generic mana is taken off, so one Forest pays. The
        // land is one of the player's land plays, and each card played gains 2 life.
        Scenario::new("Urianger Augurelt's exiled cards are played for {2} less and gain life")
            .permanents(
                P0,
                &[
                    Permanent::new(URIANGER).exiled_with(&[Card::Forest, BEARS]),
                    Permanent::new(Card::Forest).tapped(),
                ],
            )
            .actions(&[
                PLAYS,
                Resolve,
                ME.plays(Card::Forest),
                Resolve,
                ME.life(22),
                ME.casts(BEARS),
                stack(2),
                Resolve,
                ME.life(24),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
        // The effect changes a rule of the game, so it reaches a card exiled later in the turn (CR
        // 611.2c).
        Scenario::new("Urianger Augurelt's permission reaches a card he exiles later in the turn")
            .interaction(&[Card::BurstOfEnergy])
            .battlefield(P0, &[URIANGER, Card::Plains, Card::Forest])
            .hand(P0, &[Card::BurstOfEnergy])
            .library(P0, &[BEARS, Card::Island])
            .actions(&[
                PLAYS,
                Resolve,
                ME.casts(Card::BurstOfEnergy),
                ME.targets(URIANGER),
                Resolve,
                ME.activates(URIANGER, 1),
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, BEARS, 1),
                ME.casts(BEARS),
                Resolve,
                Resolve,
                ME.controls(BEARS, 1),
                ME.life(22),
            ]),
        // An increase is added before the reduction is taken off (CR 601.2f): {1} and {1} more,
        // less {2}, is nothing.
        Scenario::new("Urianger Augurelt's reduction pays for a tax on the spell")
            .interaction(&[Card::SolRing, Card::ThaliaGuardianOfThraben])
            .permanents(
                P0,
                &[Permanent::new(URIANGER).exiled_with(&[Card::SolRing])],
            )
            .battlefield(P1, &[Card::ThaliaGuardianOfThraben])
            .actions(&[
                PLAYS,
                Resolve,
                ME.casts(Card::SolRing),
                Resolve,
                Resolve,
                ME.controls(Card::SolRing, 1),
            ]),
        // The permission lasts until end of turn, and the cards stay exiled.
        Scenario::new("Urianger Augurelt's exiled cards can't be played on the next turn")
            .permanents(
                P0,
                &[Permanent::new(URIANGER).exiled_with(&[Prop::ColorlessCreature])],
            )
            .library(P1, &[Card::Island, Card::Island])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                PLAYS,
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Exile, Prop::ColorlessCreature, 1),
                // Pass, each of his two abilities, and the land drawn: not Ornithopter.
                ME.deciding(DecisionKind::Priority, 4),
            ]),
    ];
}
