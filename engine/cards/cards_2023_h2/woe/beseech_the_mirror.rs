// Generated from the card store by `just card header`: notes go below the end marker.
//! Beseech the Mirror {1}{B}{B}{B}
//! Sorcery
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Search your library for a card, exile it face down, then shuffle. If this spell was bargained,
//! you may cast the exiled card without paying its mana cost if that spell's mana value is 4 or
//! less. Put the exiled card into your hand if it wasn't cast this way.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeseechTheMirror
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), Filter::Any, Found::ExileFaceDown),
        for_each_object(
            those(),
            &sequence(&[
                if_then(
                    Condition::Paid(CastingKind::Bargain),
                    &Effect::MayCast {
                        player: you(),
                        card: Objects::Each,
                        terms: &CastTerms::FREE,
                        free_below: Some(Amount::Fixed(5)),
                        copy: false,
                        face: CastFace::Up,
                        within_x: false,
                        any_number: false,
                        instead: None,
                    },
                ),
                if_then(
                    Condition::Not(&Condition::Did),
                    &return_to_hand(Objects::Each),
                ),
            ]),
        ),
    ]))])
    .casting(&[CastingOption::Bargain])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::FOOD_TOKEN;

    const BESEECH: &str = Card::BeseechTheMirror;
    const BOLT: &str = Card::LightningBolt;
    const BARGAINED: Action = Action::Cast {
        player: P0,
        card: BESEECH,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    const RAGE: &str = Card::MonstrousRage;
    /// The Role token that Monstrous Rage attaches to its target.
    const ROLE: &str = "Monster";
    /// An enchantment, and the maker of the creature token `KNIGHT_TOKEN`.
    const VIGIL: &str = Card::HopefulVigil;
    const KNIGHT_TOKEN: &str = "Knight Token";

    // A token on the battlefield needs its maker in the setup, so a maker that is not in play
    // lies in the graveyard.
    pub const SCENARIOS: &[Scenario] = &[
        // Mishra's Bauble is the sacrificed artifact. The found Lightning Bolt is cast free at
        // once, so it is not put into the hand.
        Scenario::new("Bargained Beseech the Mirror casts the found card for free")
            .interaction(&[BOLT, Card::MishrasBauble])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::MishrasBauble,
                ],
            )
            .hand(P0, &[BESEECH])
            .library(P0, &[BOLT, Card::Swamp])
            .actions(&[
                BARGAINED,
                Resolve,
                ME.picks(BOLT),
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                THEM.life(17),
                ME.has(Zone::Hand, BOLT, 0),
                ME.has(Zone::Graveyard, BOLT, 1),
                ME.has(Zone::Graveyard, Card::MishrasBauble, 1),
            ]),
        Scenario::new("Beseech the Mirror that was not bargained puts the card into hand")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[BESEECH])
            .library(P0, &[BOLT, Card::Swamp])
            .actions(&[
                ME.casts(BESEECH),
                Resolve,
                ME.picks(BOLT),
                ME.has(Zone::Hand, BOLT, 1),
                ME.has(Zone::Exile, BOLT, 0),
                THEM.life(20),
            ]),
        Scenario::new("A found card of mana value five goes to hand even when bargained")
            .interaction(&[Card::MishrasBauble, Card::DoublingSeason])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::MishrasBauble,
                ],
            )
            .hand(P0, &[BESEECH])
            .library(P0, &[Card::DoublingSeason, Card::Swamp])
            .actions(&[
                BARGAINED,
                Resolve,
                ME.picks(Card::DoublingSeason),
                ME.has(Zone::Hand, Card::DoublingSeason, 1),
            ]),
        Scenario::new("The opponent does not see the face-down card unless it is cast")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[BESEECH])
            .library(P0, &[BOLT, Card::Swamp])
            .actions(&[
                ME.casts(BESEECH),
                Resolve,
                ME.picks(BOLT),
                ME.has(Zone::Hand, BOLT, 1),
                THEM.has(Zone::Hand, BOLT, 0),
            ]),
        // The creature is neither an artifact, an enchantment nor a token, so it can't be
        // sacrificed, but the Role behind it can.
        Scenario::new(
            "Bargain gives up any of four permanents, a Role behind a creature among them",
        )
        .interaction(&[RAGE, VIGIL, Card::ProvisionsMerchant])
        .battlefield(
            P0,
            &[
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Mountain,
                Prop::Vanilla,
                VIGIL,
            ],
        )
        .permanents(
            P0,
            &[Permanent::token(FOOD_TOKEN), Permanent::token(KNIGHT_TOKEN)],
        )
        .graveyard(P0, &[Card::ProvisionsMerchant])
        .hand(P0, &[BESEECH, RAGE])
        .library(P0, &[Card::Mountain, Card::Swamp])
        .actions(&[
            ME.casts(RAGE),
            ME.targets(Prop::Vanilla),
            Resolve,
            BARGAINED,
            ME.picks(ROLE),
            ME.controls(ROLE, 0),
            ME.controls(Prop::Vanilla, 1),
            Resolve,
            ME.picks(Card::Mountain),
            ME.has(Zone::Hand, Card::Mountain, 1),
        ]),
        // The creature token is given up, and its Role goes to the graveyard after it.
        Scenario::new("Bargain gives up a creature token or the Role behind it")
            .interaction(&[RAGE, VIGIL])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                ],
            )
            .permanents(P0, &[Permanent::token(KNIGHT_TOKEN)])
            .graveyard(P0, &[VIGIL])
            .hand(P0, &[BESEECH, RAGE])
            .library(P0, &[Card::Mountain, Card::Swamp])
            .actions(&[
                ME.casts(RAGE),
                Resolve,
                BARGAINED,
                ME.picks(KNIGHT_TOKEN),
                ME.controls(KNIGHT_TOKEN, 0),
                Resolve,
                ME.picks(Card::Mountain),
                ME.has(Zone::Hand, Card::Mountain, 1),
                ME.controls(ROLE, 0),
            ]),
        // A player sacrifices only permanents they control, so the opponent's Role stays.
        Scenario::new("Bargain can't give up the opponent's Role on the same creature")
            .interaction(&[RAGE, Card::ProvisionsMerchant])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Prop::Vanilla,
                ],
            )
            .permanents(P0, &[Permanent::token(FOOD_TOKEN)])
            .graveyard(P0, &[Card::ProvisionsMerchant])
            .hand(P0, &[BESEECH, RAGE])
            .library(P0, &[Card::Mountain, Card::Swamp])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[RAGE])
            .actions(&[
                ME.casts(RAGE),
                ME.passes(),
                THEM.casts(RAGE),
                Resolve,
                Resolve,
                ME.controls(ROLE, 1),
                THEM.controls(ROLE, 1),
                BARGAINED,
                ME.picks(ROLE),
                ME.controls(ROLE, 0),
                ME.controls(FOOD_TOKEN, 1),
                THEM.controls(ROLE, 1),
                Resolve,
                ME.picks(Card::Mountain),
                ME.has(Zone::Hand, Card::Mountain, 1),
            ]),
        // A human is asked to pick the Role even though nothing else can be given up. No human
        // plays a scenario, so here the engine takes the Role without a question.
        Scenario::new("Bargain with only a Role to give up")
            .interaction(&[RAGE])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[BESEECH, RAGE])
            .library(P0, &[Card::Mountain, Card::Swamp])
            .actions(&[
                ME.casts(RAGE),
                Resolve,
                BARGAINED,
                ME.controls(ROLE, 0),
                ME.controls(Prop::Vanilla, 1),
                Resolve,
                ME.picks(Card::Mountain),
                ME.has(Zone::Hand, Card::Mountain, 1),
            ]),
    ];
}
