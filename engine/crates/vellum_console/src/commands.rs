//! Registration of every console command specification.

use crate::registry::{Registry, help_runner, stub_runner};
use crate::spec::{ArgKind, ArgSpec, CommandSpec, FlagSpec, ObjectFilter, Scope, Tier};

const WITH_RULES_FLAG: FlagSpec = FlagSpec {
    name: "with-rules",
    value: None,
    summary: "Run state-based actions and triggers after the edit",
};

const SURGERY_FLAGS: &[FlagSpec] = &[WITH_RULES_FLAG];

const MOVE_FLAGS: &[FlagSpec] = &[
    FlagSpec {
        name: "top",
        value: None,
        summary: "Place on top of the destination library",
    },
    FlagSpec {
        name: "bottom",
        value: None,
        summary: "Place on the bottom of the destination library",
    },
    WITH_RULES_FLAG,
];

const SPAWN_FLAGS: &[FlagSpec] = &[
    FlagSpec {
        name: "for",
        value: Some(ArgKind::Player),
        summary: "Player who owns and controls the spawned card",
    },
    WITH_RULES_FLAG,
];

const REWIND_FLAGS: &[FlagSpec] = &[
    FlagSpec {
        name: "reroll",
        value: None,
        summary: "Assign a new AI seed after rewinding",
    },
    FlagSpec {
        name: "reshuffle",
        value: None,
        summary: "Discard recorded chance outcomes after the rewind point",
    },
];

/// Every command specification in the console grammar.
pub const ALL_SPECS: &[CommandSpec] = &[
    // Diagnostics
    CommandSpec {
        name: "history",
        summary: "List command history",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "status",
        summary: "Show screen, game, session thread, decision, panic, recovery, and version",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "decision",
        summary: "Show the open decision and its indexed candidates",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "log",
        summary: "Show the last n journal lines",
        args: &[ArgSpec {
            name: "n",
            kind: ArgKind::Int {
                min: 1,
                max: 100_000,
            },
            optional: true,
        }],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "threads",
        summary: "List active threads and their state",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "version",
        summary: "Show build version information",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "help",
        summary: "Show available commands or details for one command",
        args: &[ArgSpec {
            name: "command",
            kind: ArgKind::Text,
            optional: true,
        }],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    // Game state
    CommandSpec {
        name: "board",
        summary: "Show battlefield state for a player or the whole table",
        args: &[ArgSpec {
            name: "player",
            kind: ArgKind::Player,
            optional: true,
        }],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "zone",
        summary: "List objects in a player's zone",
        args: &[
            ArgSpec {
                name: "player",
                kind: ArgKind::Player,
                optional: false,
            },
            ArgSpec {
                name: "zone",
                kind: ArgKind::Zone,
                optional: false,
            },
        ],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "object",
        summary: "Inspect one object in detail",
        args: &[ArgSpec {
            name: "object",
            kind: ArgKind::Object(ObjectFilter::Any),
            optional: false,
        }],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "stack",
        summary: "Show spells and abilities on the stack",
        args: &[],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "pending",
        summary: "Show pending triggers and state-based actions",
        args: &[],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "effects",
        summary: "Show active continuous effects",
        args: &[],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "triggers",
        summary: "Show waiting triggered abilities",
        args: &[],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "events",
        summary: "Show the last n game events",
        args: &[ArgSpec {
            name: "n",
            kind: ArgKind::Int {
                min: 1,
                max: 100_000,
            },
            optional: true,
        }],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "replay",
        summary: "Show the last n replay entries",
        args: &[ArgSpec {
            name: "n",
            kind: ArgKind::Int {
                min: 1,
                max: 100_000,
            },
            optional: true,
        }],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "find",
        summary: "Search objects in the game by text",
        args: &[ArgSpec {
            name: "text",
            kind: ArgKind::Text,
            optional: false,
        }],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "check",
        summary: "Verify game state invariants",
        args: &[],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "diff",
        summary: "Show state changes since the previous view",
        args: &[],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "why",
        summary: "Explain why an object has its current characteristics or legality",
        args: &[ArgSpec {
            name: "object",
            kind: ArgKind::Object(ObjectFilter::Any),
            optional: false,
        }],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    // Decisions
    CommandSpec {
        name: "choose",
        summary: "Answer the open decision with a candidate",
        args: &[ArgSpec {
            name: "candidate",
            kind: ArgKind::Candidate,
            optional: false,
        }],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "pass",
        summary: "Pass priority",
        args: &[],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "delegate",
        summary: "Have the AI answer the open decision for the player",
        args: &[],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "concede",
        summary: "Concede the current game",
        args: &[],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "undo",
        summary: "Take back the last n human decisions",
        args: &[ArgSpec {
            name: "n",
            kind: ArgKind::Int {
                min: 1,
                max: 10_000,
            },
            optional: true,
        }],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    // Time travel
    CommandSpec {
        name: "checkpoints",
        summary: "List decision and turn checkpoints in the replay",
        args: &[],
        flags: &[],
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "rewind decision",
        summary: "Rewind back n human decisions",
        args: &[ArgSpec {
            name: "n",
            kind: ArgKind::Checkpoint,
            optional: false,
        }],
        flags: REWIND_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "rewind turn",
        summary: "Rewind to the start of turn n",
        args: &[ArgSpec {
            name: "n",
            kind: ArgKind::Checkpoint,
            optional: false,
        }],
        flags: REWIND_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    // Surgery
    CommandSpec {
        name: "move",
        summary: "Move an object to another zone",
        args: &[
            ArgSpec {
                name: "object",
                kind: ArgKind::Object(ObjectFilter::Editable),
                optional: false,
            },
            ArgSpec {
                name: "zone",
                kind: ArgKind::Zone,
                optional: false,
            },
        ],
        flags: MOVE_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "exile",
        summary: "Exile an object",
        args: &[ArgSpec {
            name: "object",
            kind: ArgKind::Object(ObjectFilter::Editable),
            optional: false,
        }],
        flags: SURGERY_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "destroy",
        summary: "Move a permanent to its owner's graveyard",
        args: &[ArgSpec {
            name: "object",
            kind: ArgKind::Object(ObjectFilter::Battlefield),
            optional: false,
        }],
        flags: SURGERY_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "bounce",
        summary: "Return a permanent to its owner's hand",
        args: &[ArgSpec {
            name: "object",
            kind: ArgKind::Object(ObjectFilter::Battlefield),
            optional: false,
        }],
        flags: SURGERY_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "remove",
        summary: "Remove a spell or ability from the stack",
        args: &[ArgSpec {
            name: "stack_entry",
            kind: ArgKind::Object(ObjectFilter::Stack),
            optional: false,
        }],
        flags: SURGERY_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "skip-trigger",
        summary: "Remove a triggered ability from the stack without resolving it",
        args: &[ArgSpec {
            name: "stack_entry",
            kind: ArgKind::Object(ObjectFilter::StackTrigger),
            optional: false,
        }],
        flags: SURGERY_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "life",
        summary: "Set a player's life total",
        args: &[
            ArgSpec {
                name: "player",
                kind: ArgKind::Player,
                optional: false,
            },
            ArgSpec {
                name: "amount",
                kind: ArgKind::Int {
                    min: -1_000_000,
                    max: 1_000_000,
                },
                optional: false,
            },
        ],
        flags: SURGERY_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "counters",
        summary: "Set or adjust counters on an object",
        args: &[
            ArgSpec {
                name: "object",
                kind: ArgKind::Object(ObjectFilter::Editable),
                optional: false,
            },
            ArgSpec {
                name: "kind",
                kind: ArgKind::CounterKind,
                optional: false,
            },
            ArgSpec {
                name: "count",
                kind: ArgKind::Int {
                    min: -1_000_000,
                    max: 1_000_000,
                },
                optional: false,
            },
        ],
        flags: SURGERY_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "tap",
        summary: "Tap a permanent",
        args: &[ArgSpec {
            name: "object",
            kind: ArgKind::Object(ObjectFilter::Battlefield),
            optional: false,
        }],
        flags: SURGERY_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "untap",
        summary: "Untap a permanent",
        args: &[ArgSpec {
            name: "object",
            kind: ArgKind::Object(ObjectFilter::Battlefield),
            optional: false,
        }],
        flags: SURGERY_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "control",
        summary: "Change a permanent's controller",
        args: &[
            ArgSpec {
                name: "object",
                kind: ArgKind::Object(ObjectFilter::Battlefield),
                optional: false,
            },
            ArgSpec {
                name: "player",
                kind: ArgKind::Player,
                optional: false,
            },
        ],
        flags: SURGERY_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "spawn",
        summary: "Create a card in a zone",
        args: &[
            ArgSpec {
                name: "card",
                kind: ArgKind::Card,
                optional: false,
            },
            ArgSpec {
                name: "zone",
                kind: ArgKind::Zone,
                optional: true,
            },
        ],
        flags: SPAWN_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "end-turn",
        summary: "End the current turn",
        args: &[],
        flags: SURGERY_FLAGS,
        scope: Scope::Game,
        tier: Tier::Player,
    },
    // Session and process
    CommandSpec {
        name: "saves",
        summary: "List available save files",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "resume",
        summary: "Resume a saved game",
        args: &[ArgSpec {
            name: "save",
            kind: ArgKind::Save,
            optional: true,
        }],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "abandon",
        summary: "Stop and detach the game thread",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "restart",
        summary: "Relaunch the desktop app in recovery mode in a new process",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "reload",
        summary: "Reload the desktop library in recovery mode in the same process",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "exit-recovery",
        summary: "Leave recovery mode and clear the recovery marker",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "safe-mode",
        summary: "Enable or disable safe mode (baseline tier, no audio, no animations)",
        args: &[ArgSpec {
            name: "state",
            kind: ArgKind::Keyword(&["on", "off"]),
            optional: false,
        }],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "background list",
        summary: "List the gameplay backgrounds and the one shown now",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "background auto",
        summary: "Show the background drawn for this game again",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "background",
        summary: "Show the gameplay background with this name for this session",
        args: &[ArgSpec {
            name: "name",
            kind: ArgKind::Text,
            optional: false,
        }],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "version use",
        summary: "Switch to the previous or seed build version",
        args: &[ArgSpec {
            name: "target",
            kind: ArgKind::Keyword(&["previous", "seed"]),
            optional: false,
        }],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "settings reset",
        summary: "Reset user settings to defaults",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "cache clear",
        summary: "Clear cached assets and temporary data",
        args: &[],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "report",
        summary: "File a bug report with the console transcript attached",
        args: &[ArgSpec {
            name: "text",
            kind: ArgKind::Text,
            optional: true,
        }],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "save export",
        summary: "Export the current save file to a path (desktop only)",
        args: &[ArgSpec {
            name: "path",
            kind: ArgKind::Text,
            optional: false,
        }],
        flags: &[],
        scope: Scope::Process,
        tier: Tier::Player,
    },
    // Client
    CommandSpec {
        name: "ui reset",
        summary: "Drop held cards, close overlays, clear focus, and rebuild the table",
        args: &[],
        flags: &[],
        scope: Scope::Client,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "reopen-seat",
        summary: "Open a disconnected guest's seat for a guest on another device",
        args: &[ArgSpec {
            name: "seat",
            kind: ArgKind::Int { min: 1, max: 5 },
            optional: false,
        }],
        flags: &[],
        scope: Scope::Client,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "update check",
        summary: "Check for a newer version now instead of at the next half-hour poll",
        args: &[],
        flags: &[],
        scope: Scope::Client,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "tree",
        summary: "Print the live UI element tree",
        args: &[],
        flags: &[],
        scope: Scope::Client,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "png",
        summary: "Capture a screenshot of the current frame",
        args: &[],
        flags: &[],
        scope: Scope::Client,
        tier: Tier::Player,
    },
    CommandSpec {
        name: "do",
        summary: "Run a UI drive-script action",
        args: &[ArgSpec {
            name: "action",
            kind: ArgKind::Text,
            optional: false,
        }],
        flags: &[],
        scope: Scope::Client,
        tier: Tier::Player,
    },
    // Tools builds only
    CommandSpec {
        name: "fixture",
        summary: "Load a client test fixture",
        args: &[ArgSpec {
            name: "name",
            kind: ArgKind::Text,
            optional: false,
        }],
        flags: &[],
        scope: Scope::Client,
        tier: Tier::Tools,
    },
    CommandSpec {
        name: "playground",
        summary: "Open the card playground for a card",
        args: &[ArgSpec {
            name: "card",
            kind: ArgKind::Card,
            optional: false,
        }],
        flags: &[],
        scope: Scope::Client,
        tier: Tier::Tools,
    },
];

/// Hosts without a desktop library cannot reload it or relaunch its process.
#[must_use]
pub fn unsupported_host(cmd: &crate::ParsedCommand) -> crate::Reply {
    crate::Reply::err(format!("{} is unavailable on this host", cmd.name))
}

/// Registers every command in [`ALL_SPECS`] on `registry`.
pub fn register_all<C>(registry: &mut Registry<C>) {
    for &spec in ALL_SPECS {
        let runner: crate::Runner<C> = match spec.name {
            "help" => help_runner,
            "restart" | "reload" => |_, cmd, _| unsupported_host(cmd),
            _ => stub_runner,
        };
        registry.register(spec, runner);
    }
}
