//! What a card whose text was changed creates or enters as: the tokens that a replacement effect of it
//! creates, the Army that it amasses, the copy or form it enters as, and the abilities that its text
//! gives a token.

use vellum_card::{Colors, Subtype, TextWord, TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::Scenario;
use vellum_scenario_types::prelude::{ME, P0, P1, Resolve, THEM, advance_to};

use super::{ELF_TOKEN, ELVES, EVOLUTION, GOBLIN_TOKEN, run_all};
use crate::names;
use crate::props::Prop;

/// Quina, Qu Gourmet adds "a 1/1 green Frog creature token" to the tokens created, and its "Frog"
/// reads "Elf". Dragon Fodder's text is as printed.
const EVOLUTION_ON_QUINA: Scenario =
    Scenario::new("Artificial Evolution makes Quina, Qu Gourmet add an Elf and no Frog")
        .interaction(&[
            EVOLUTION,
            names::QUINA_QU_GOURMET,
            names::DRAGON_FODDER,
            ELVES,
        ])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::ISLAND,
                names::QUINA_QU_GOURMET,
                ELVES,
            ],
        )
        .hand(P0, &[names::DRAGON_FODDER, EVOLUTION])
        .actions(&[
            ME.casts(EVOLUTION),
            ME.targets(names::QUINA_QU_GOURMET),
            Resolve,
            ME.chooses_named("Frog"),
            ME.chooses_named("Elf"),
            ME.casts(names::DRAGON_FODDER),
            Resolve,
            ME.controls(GOBLIN_TOKEN, 2),
            ME.controls("Frog Token", 0),
            ME.controls(ELF_TOKEN, 1),
            ME.has_subtype(ELF_TOKEN, Subtype::Frog, false),
        ]);

/// Divine Visitation's "4/4 white Angel creature tokens" that "are created instead" are Elves.
const EVOLUTION_ON_DIVINE_VISITATION: Scenario =
    Scenario::new("Artificial Evolution makes Divine Visitation create Elves instead")
        .interaction(&[
            EVOLUTION,
            names::DIVINE_VISITATION,
            names::DRAGON_FODDER,
            ELVES,
        ])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::ISLAND,
                names::DIVINE_VISITATION,
                ELVES,
            ],
        )
        .hand(P0, &[names::DRAGON_FODDER, EVOLUTION])
        .actions(&[
            ME.casts(EVOLUTION),
            ME.targets(names::DIVINE_VISITATION),
            Resolve,
            ME.chooses_named("Angel"),
            ME.chooses_named("Elf"),
            ME.casts(names::DRAGON_FODDER),
            Resolve,
            ME.controls(GOBLIN_TOKEN, 0),
            ME.controls("Angel Token", 0),
            ME.controls(ELF_TOKEN, 2),
            ME.token_pt(ELF_TOKEN, 4, 4),
        ]);

#[test]
fn a_token_that_a_replacement_creates_reads_its_changed_words() {
    run_all(&[&EVOLUTION_ON_QUINA, &EVOLUTION_ON_DIVINE_VISITATION]);
}

/// Dreadhorde Invasion amasses Zombies in its controller's upkeep.
const INVASION: Scenario = Scenario::setup()
    .interaction(&[
        EVOLUTION,
        names::MIND_BEND,
        names::DREADHORDE_INVASION,
        ELVES,
    ])
    .battlefield(P0, &[names::ISLAND, names::DREADHORDE_INVASION])
    .library(P0, &[names::PLAINS])
    .library(P1, &[names::PLAINS, ELVES]);

/// "Zombies" is a word of the text. "Black" and "Army" are the rule's words for the token that amass
/// creates (CR 701.47a), which no text change on the card reaches.
const TEXT_CHANGES_ON_AMASS: [Scenario; 2] = [
    INVASION
        .titled("Artificial Evolution makes Dreadhorde Invasion amass Elves")
        .hand(P0, &[EVOLUTION])
        .actions(&[
            ME.casts(EVOLUTION),
            ME.targets(names::DREADHORDE_INVASION),
            Resolve,
            ME.chooses_named("Zombie"),
            ME.chooses_named("Elf"),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.controls("Zombie Army Token", 0),
            ME.controls("Elf Army Token", 1),
            ME.has_subtype("Elf Army Token", Subtype::Army, true),
            ME.has_subtype("Elf Army Token", Subtype::Zombie, false),
            ME.token_pt("Elf Army Token", 1, 1),
        ]),
    INVASION
        .titled("Mind Bend leaves the Army of Dreadhorde Invasion black")
        .hand(P0, &[names::MIND_BEND])
        .actions(&[
            ME.casts(names::MIND_BEND),
            ME.targets(names::DREADHORDE_INVASION),
            Resolve,
            ME.chooses_word(TextWord::Color(Colors::BLACK)),
            ME.chooses_word(TextWord::Color(Colors::BLUE)),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.controls("Zombie Army Token", 1),
            ME.colored(Zone::Battlefield, "Zombie Army Token", Colors::BLACK),
        ]),
];

#[test]
fn amass_reads_the_changed_creature_type_and_no_other_word() {
    run_all(&TEXT_CHANGES_ON_AMASS.each_ref());
}

/// "Except it's a Spirit in addition to its other types" of Mirrorhall Mimic reads "Elf" as the
/// spell resolves.
const EVOLUTION_ON_MIRRORHALL_MIMIC: Scenario =
    Scenario::new("Artificial Evolution makes Mirrorhall Mimic enter as an Elf and no Spirit")
        .interaction(&[EVOLUTION, names::MIRRORHALL_MIMIC, ELVES])
        .battlefield(P0, &[names::ISLAND; 5])
        .battlefield(P1, &[Prop::GreenCreature])
        .hand(P0, &[EVOLUTION, names::MIRRORHALL_MIMIC])
        .library(P1, &[ELVES])
        .actions(&[
            ME.casts(names::MIRRORHALL_MIMIC),
            ME.casts(EVOLUTION),
            ME.targets(names::MIRRORHALL_MIMIC),
            Resolve,
            ME.chooses_named("Spirit"),
            ME.chooses_named("Elf"),
            Resolve,
            ME.picks_up_to(Prop::GreenCreature),
            ME.controls(Prop::GreenCreature, 1),
            ME.has_subtype(Prop::GreenCreature, Subtype::Bear, true),
            ME.has_subtype(Prop::GreenCreature, Subtype::Elf, true),
            ME.has_subtype(Prop::GreenCreature, Subtype::Spirit, false),
        ]);

/// "A 1/6 Wall artifact creature with defender" is a form of Primal Clay's text.
const EVOLUTION_ON_PRIMAL_CLAY: Scenario =
    Scenario::new("Artificial Evolution makes Primal Clay enter as a 1/6 Elf and no Wall")
        .interaction(&[EVOLUTION, names::PRIMAL_CLAY, ELVES])
        .battlefield(P0, &[names::ISLAND; 5])
        .hand(P0, &[EVOLUTION, names::PRIMAL_CLAY])
        .library(P1, &[ELVES])
        .actions(&[
            ME.casts(names::PRIMAL_CLAY),
            ME.casts(EVOLUTION),
            ME.targets(names::PRIMAL_CLAY),
            Resolve,
            ME.chooses_named("Wall"),
            ME.chooses_named("Elf"),
            Resolve,
            ME.chooses_form(2),
            ME.pt(names::PRIMAL_CLAY, 1, 6),
            ME.has_subtype(names::PRIMAL_CLAY, Subtype::Elf, true),
            ME.has_subtype(names::PRIMAL_CLAY, Subtype::Wall, false),
        ]);

#[test]
fn an_entering_permanent_reads_the_changed_words_of_its_exception() {
    run_all(&[&EVOLUTION_ON_MIRRORHALL_MIMIC, &EVOLUTION_ON_PRIMAL_CLAY]);
}

/// Realm of Koh creates a Spirit with "This token can't block or be blocked by non-Spirit
/// creatures." Its "Spirit" reads "Elf" as the land creates one on turn 1.
const ELF_OF_KOH: Scenario = Scenario::setup()
    .interaction(&[EVOLUTION, names::REALM_OF_KOH, names::CLONE, ELVES])
    .hand(P0, &[EVOLUTION])
    .library(P0, &[names::PLAINS])
    .library(P1, &[names::PLAINS]);

/// The ability that a creator's text gives a token in quotation marks names an Elf too, and so does
/// that of a copy of the token (CR 707.2).
const EVOLUTION_ON_REALM_OF_KOH: [Scenario; 2] = [
    // The Elves may block the token and the Bear may not: one creature, or no block.
    ELF_OF_KOH
        .titled("a token's own ability reads the changed creature type")
        .battlefield(
            P0,
            &[
                names::REALM_OF_KOH,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::ISLAND,
            ],
        )
        .battlefield(P1, &[ELVES, Prop::GreenCreature])
        .actions(&[
            ME.casts(EVOLUTION),
            ME.targets(names::REALM_OF_KOH),
            Resolve,
            ME.chooses_named("Spirit"),
            ME.chooses_named("Elf"),
            ME.activates(names::REALM_OF_KOH, 2),
            Resolve,
            ME.controls(ELF_TOKEN, 1),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELF_TOKEN),
            ME.passes(),
            THEM.deciding(DecisionKind::Blocker, 2),
        ]),
    // As printed, the copy could block no Elf, and nothing would be asked.
    ELF_OF_KOH
        .titled("a copy of a token has its ability with the changed creature type")
        .battlefield(
            P0,
            &[
                names::REALM_OF_KOH,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                ELVES,
            ],
        )
        .battlefield(P1, &[names::ISLAND; 4])
        .hand(P1, &[names::CLONE])
        .actions(&[
            ME.casts(EVOLUTION),
            ME.targets(names::REALM_OF_KOH),
            Resolve,
            ME.chooses_named("Spirit"),
            ME.chooses_named("Elf"),
            ME.activates(names::REALM_OF_KOH, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::CLONE),
            Resolve,
            THEM.picks_up_to(ELF_TOKEN),
            THEM.controls(ELF_TOKEN, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELVES),
            ME.done_attacking(),
            ME.passes(),
            THEM.deciding(DecisionKind::Blocker, 2),
        ]),
];

#[test]
fn a_tokens_own_ability_reads_the_changed_words_of_its_creator() {
    run_all(&EVOLUTION_ON_REALM_OF_KOH.each_ref());
}
