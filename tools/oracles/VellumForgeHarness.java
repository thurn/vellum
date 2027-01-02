package vellum;

import com.google.common.collect.ListMultimap;
import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import forge.GuiDesktop;
import forge.ai.AiCostDecision;
import forge.ai.ComputerUtil;
import forge.ai.ComputerUtilCost;
import forge.ai.LobbyPlayerAi;
import forge.ai.PlayerControllerAi;
import forge.StaticData;
import forge.ai.ComputerUtilMana;
import forge.card.CardType;
import forge.card.ColorSet;
import forge.card.CardStateName;
import forge.card.ICardFace;
import forge.deck.Deck;
import forge.game.ability.effects.RollDiceEffect;
import forge.game.Game;
import forge.game.GameEntity;
import forge.game.GameEntityCounterTable;
import forge.game.GameObject;
import forge.game.GameRules;
import forge.game.GameStage;
import forge.game.GameState;
import forge.game.GameType;
import forge.game.Match;
import forge.game.card.Card;
import forge.game.card.CardCollection;
import forge.game.card.CardCollectionView;
import forge.game.card.CardCopyService;
import forge.game.card.CardLists;
import forge.game.card.CardPlayOption;
import forge.game.card.CardPredicates;
import forge.game.card.CardState;
import forge.game.card.CounterEnumType;
import forge.game.card.CounterType;
import forge.game.combat.Combat;
import forge.game.combat.CombatUtil;
import forge.game.cost.Cost;
import forge.game.cost.CostBeholdExile;
import forge.game.cost.CostBlight;
import forge.game.cost.CostChooseCreatureType;
import forge.game.cost.CostDiscard;
import forge.game.cost.CostExile;
import forge.game.cost.CostExileFromStack;
import forge.game.cost.CostExiledMoveToGrave;
import forge.game.cost.CostForage;
import forge.game.cost.CostPayment;
import forge.game.cost.CostPutCardToLib;
import forge.game.cost.CostPayEnergy;
import forge.game.cost.CostPayLife;
import forge.game.cost.CostPart;
import forge.game.cost.CostPartMana;
import forge.game.cost.CostPartWithList;
import forge.game.cost.CostPromiseGift;
import forge.game.cost.CostRemoveAnyCounter;
import forge.game.cost.CostRemoveCounter;
import forge.game.cost.CostReturn;
import forge.game.cost.CostReveal;
import forge.game.cost.CostSacrifice;
import forge.game.cost.CostTap;
import forge.game.cost.CostTapType;
import forge.game.cost.CostTeamwork;
import forge.game.cost.CostUnattach;
import forge.game.cost.ICostVisitor;
import forge.game.cost.PaymentDecision;
import forge.game.keyword.Keyword;
import forge.card.mana.ManaAtom;
import forge.card.mana.ManaCost;
import forge.game.mana.Mana;
import forge.game.mana.ManaPool;
import forge.game.phase.PhaseHandler;
import forge.game.phase.PhaseType;
import forge.game.player.DelayedReveal;
import forge.game.player.Player;
import forge.game.player.PlayerActionConfirmMode;
import forge.game.player.PlayerCollection;
import forge.game.player.PlayerController.BinaryChoiceType;
import forge.game.player.PlayerController;
import forge.game.player.RegisteredPlayer;
import forge.game.ability.AbilityKey;
import forge.game.ability.AbilityUtils;
import forge.game.ability.ApiType;
import forge.game.ability.effects.CharmEffect;
import forge.game.mana.ManaCostBeingPaid;
import forge.game.replacement.ReplacementEffect;
import forge.game.replacement.ReplacementType;
import forge.game.spellability.AbilitySub;
import forge.game.spellability.OptionalCost;
import forge.game.spellability.OptionalCostValue;
import forge.game.spellability.SpellAbility;
import forge.game.spellability.SpellAbilityStackInstance;
import forge.game.spellability.TargetRestrictions;
import forge.game.staticability.StaticAbilityMode;
import forge.game.staticability.StaticAbilityMustBlock;
import forge.game.trigger.Trigger;
import forge.game.trigger.TriggerType;
import forge.game.trigger.WrappedAbility;
import forge.game.zone.ZoneType;
import forge.gui.GuiBase;
import forge.localinstance.properties.ForgePreferences.FPref;
import forge.model.FModel;
import forge.util.Localizer;
import forge.util.MyRandom;
import forge.util.collect.FCollectionView;
import java.io.IOException;
import java.io.Reader;
import java.io.Writer;
import java.lang.management.ManagementFactory;
import java.lang.management.ThreadMXBean;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Comparator;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collection;
import java.util.Collections;
import java.util.HashSet;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.function.Consumer;
import java.util.function.Predicate;
import java.util.Map;
import java.util.Optional;
import java.util.Random;
import java.util.Set;
import java.util.stream.Collectors;
import org.apache.commons.lang3.tuple.ImmutablePair;

/**
 * Plays Vellum's scenarios in Forge (docs/engine-architecture.md, section 17.2).
 *
 * <p>`vl oracle` writes each scenario in Forge's vocabulary: a `forge.game.GameState` text for the
 * setup and the scenario's steps, with card names, phases, ability selectors and optional costs
 * already mapped. This harness loads the state into a fresh two-player game and runs Forge's own
 * game loop with a scripted controller for both seats, a {@link PlayerControllerAi} whose
 * priority decisions and scripted questions come from the steps. Forge asks some questions Vellum
 * answers itself (a single candidate, mana payment, ordering); those keep the AI's answer and
 * are logged. Asserts are checked at the decision they precede, as Vellum's runner does.
 *
 * <p>Usage: {@code java -cp <forge jar>:<classes> vellum.VellumForgeHarness IN.json OUT.json}, from
 * Forge's forge-gui directory, the assets directory a desktop build reads. With
 * VELLUM_FORGE_TRACE set, each result's notes also list every priority and the choice that made
 * it a decision, for debugging a scenario.
 */
public final class VellumForgeHarness {
    /** How Forge's scripts say that the cards of a discard share a name. */
    private static final String SAME_NAME = "+WithSameName";

    /** The cards a discard names, without the marker that is no property of a card. */
    static String[] discardTypes(CostDiscard discard) {
        return discard.getType().replace(SAME_NAME, "").split(";");
    }
    private static final Set<String> MODE_ANSWERS = Set.of("Mode");

    private VellumForgeHarness() {}

    public static void main(String[] args) throws Exception {
        Throwable[] failure = new Throwable[1];
        // Forge runs game actions synchronously only on a thread whose name starts with "Game"
        // (ThreadUtil.isGameThread); elsewhere it hands them to its executor.
        Thread thread = new Thread(() -> {
            try {
                run(Path.of(args[0]), Path.of(args[1]));
            } catch (Throwable t) {
                failure[0] = t;
            }
        }, "Game-vellum");
        thread.start();
        thread.join();
        if (failure[0] != null) {
            failure[0].printStackTrace();
            System.exit(2);
        }
        // Forge leaves non-daemon worker threads behind.
        System.exit(0);
    }

    private static void run(Path in, Path out) throws IOException {
        GuiBase.setInterface(new GuiDesktop());
        FModel.initialize(null, preferences -> {
            preferences.setPref(FPref.LOAD_CARD_SCRIPTS_LAZILY, true);
            preferences.setPref(FPref.UI_LANGUAGE, "en-US");
            return null;
        });
        JsonArray scenarios;
        try (Reader reader = Files.newBufferedReader(in)) {
            scenarios = JsonParser.parseReader(reader).getAsJsonArray();
        }
        JsonArray results = new JsonArray();
        for (JsonElement element : scenarios) {
            results.add(playWithDeadline(element.getAsJsonObject()));
        }
        Gson gson = new GsonBuilder().setPrettyPrinting().disableHtmlEscaping().create();
        try (Writer writer = Files.newBufferedWriter(out)) {
            gson.toJson(results, writer);
        }
    }

    /**
     * How long one scenario may run before it counts as hung. The game loop's step count bounds
     * a loop that keeps returning, but not one call that never returns (a Forge effect that
     * spins or waits for an answer nobody gives). Without this, one such scenario left the whole
     * batch with no result until the caller's hang limit ended it. A scenario takes seconds, so
     * the limit only ever catches a hang.
     */
    private static final long SCENARIO_DEADLINE_MILLIS = 300_000;

    /**
     * How much CPU time one scenario may use before it counts as hung. A loaded machine can make
     * a scenario slow but does not raise the CPU time it needs, so this limit is far shorter than
     * the one above, which is left to catch a play that waits. One card whose Forge script never
     * stops asking for a creature used to hold its command for the whole 300 seconds.
     */
    private static final long SCENARIO_CPU_NANOS = 30_000_000_000L;

    /** How often a running scenario's CPU time is read. */
    private static final long CPU_POLL_MILLIS = 1_000;

    /** Waits for the scenario's thread to end, and says which limit it passed, or null. */
    private static String awaitScenario(Thread thread) {
        ThreadMXBean threads = ManagementFactory.getThreadMXBean();
        long deadline = System.nanoTime() + SCENARIO_DEADLINE_MILLIS * 1_000_000;
        try {
            while (true) {
                thread.join(CPU_POLL_MILLIS);
                if (!thread.isAlive()) {
                    return null;
                }
                // -1 when the thread has just ended.
                if (threads.getThreadCpuTime(thread.threadId()) >= SCENARIO_CPU_NANOS) {
                    return SCENARIO_CPU_NANOS / 1_000_000_000 + " s of CPU time";
                }
                if (System.nanoTime() >= deadline) {
                    return SCENARIO_DEADLINE_MILLIS / 1000 + " s";
                }
            }
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return "an interrupt";
        }
    }

    /**
     * Ends the game thread of a scenario that {@link #playWithDeadline} gave up on, when Forge
     * next asks its player for a choice. An effect that repeats such a choice forever would
     * otherwise use a core until the last scenario of the command had been played.
     */
    private static void stopIfAbandoned() {
        if (Thread.currentThread().isInterrupted()) {
            throw new IllegalStateException("the scenario passed its time limit");
        }
    }

    /**
     * Plays one scenario on its own game thread. When it passes a time limit, the scenario fails
     * with the stuck thread's stack, the thread is abandoned (as a daemon, so it cannot keep the
     * process alive, and interrupted, see {@link #stopIfAbandoned}) and the next scenario runs on
     * a new thread.
     */
    private static JsonObject playWithDeadline(JsonObject scenario) {
        JsonObject[] played = new JsonObject[1];
        Throwable[] thrown = new Throwable[1];
        Thread thread = new Thread(() -> {
            try {
                played[0] = new Run(scenario).play();
            } catch (Throwable t) {
                thrown[0] = t;
            }
        }, "Game-vellum-scenario");
        thread.setDaemon(true);
        thread.start();
        String passed = awaitScenario(thread);
        if (passed != null) {
            StringBuilder stack = new StringBuilder("hung: no result after " + passed + ", stuck at:");
            for (StackTraceElement frame : thread.getStackTrace()) {
                stack.append("\n  at ").append(frame);
            }
            thread.interrupt();
            JsonObject result = new JsonObject();
            result.addProperty("card", scenario.get("card").getAsString());
            result.addProperty("name", scenario.get("name").getAsString());
            result.addProperty("status", "fail");
            result.add("failures", Run.strings(List.of(stack.toString())));
            if (classifyFailures(scenario)) {
                result.addProperty("failure_kind", "crash");
            }
            result.add("notes", new JsonArray());
            return result;
        }
        if (thrown[0] != null) {
            if (thrown[0] instanceof RuntimeException runtime) {
                throw runtime;
            }
            if (thrown[0] instanceof Error error) {
                throw error;
            }
            throw new IllegalStateException(thrown[0]);
        }
        return played[0];
    }

    private static boolean classifyFailures(JsonObject scenario) {
        return scenario.has("classify_failures") && scenario.get("classify_failures").getAsBoolean();
    }

    /** Thrown from a decision once every step has been played, to leave Forge's game loop. */
    static final class ScriptDone extends Error {
        ScriptDone() {
            super(null, null, false, false);
        }
    }

    /** Something the scenario needs that its export lacks: the scenario is unsupported. */
    static final class Unsupported extends Error {
        Unsupported(String message) {
            super(message, null, false, false);
        }
    }

    /** A step Forge cannot carry out: the scenario fails with this message. */
    static final class StepFailed extends Error {
        StepFailed(String message) {
            super(message, null, false, false);
        }
    }

    /**
     * Forge's random source, seeded with the scenario's seed, which can be told the next coin
     * flip's result and which rolls dice as Vellum's did. Forge flips with
     * {@code MyRandom.getRandom().nextBoolean()} right after the flipper calls heads or tails, and
     * rolls each die with {@code MyRandom.getRandom().nextInt(sides) + 1} in
     * {@code RollDiceEffect}, with no question to the player before it. MyRandom wraps this source
     * in one that draws each value from {@link #nextInt()}: a boolean from its top bit, and a
     * bounded int from its top 31 bits as {@link Random#nextInt(int)} uses them. A flip that
     * nobody calls ({@code NoCall$}) is drawn in {@code FlipCoinEffect} with no question before
     * it, so its coin lands as Vellum's next one did.
     */
    static final class FlipRandom extends Random {
        private static final String ROLLER = "forge.game.ability.effects.RollDiceEffect";
        private static final String FLIPPER = "forge.game.ability.effects.FlipCoinEffect";
        private static final String CHOOSER = "forge.game.ability.effects.ChoosePlayerEffect";
        private static final StackWalker WALKER = StackWalker.getInstance();

        private Boolean next;
        // Vellum's die rolls, in order, or null when the dump has no trace of them.
        private final ArrayDeque<JsonObject> rolls;

        // Vellum's coin flips, in order, or null when the dump has no trace of them.
        private final ArrayDeque<JsonObject> flips;

        FlipRandom(long seed, ArrayDeque<JsonObject> rolls, ArrayDeque<JsonObject> flips) {
            super(seed);
            this.rolls = rolls;
            this.flips = flips;
        }

        void force(boolean result) {
            next = result;
        }

        @Override
        public int nextInt() {
            if (next != null) {
                int value = next ? Integer.MIN_VALUE : 0;
                next = null;
                return value;
            }
            if (drawnBy(ROLLER)) {
                return roll();
            }
            // A player chosen at random is a die roll over the players in Vellum's trace. Without
            // a roll left, the choice is one Vellum drew without a die.
            if (rolls != null && !rolls.isEmpty() && drawnBy(CHOOSER)) {
                return roll();
            }
            if (drawnBy(FLIPPER)) {
                return uncalledFlip();
            }
            return super.nextInt();
        }

        /**
         * Whether {@code effect} itself draws this value, rather than code it runs, such as a
         * shuffle. A die roll is the only draw RollDiceEffect makes, and a coin flip the only
         * one FlipCoinEffect makes.
         */
        private static boolean drawnBy(String effect) {
            return WALKER.walk(frames -> frames
                    .map(StackWalker.StackFrame::getClassName)
                    .filter(c -> !c.equals(FlipRandom.class.getName())
                            && !c.startsWith("forge.util.MyRandom")
                            && !c.equals("forge.util.Aggregates")
                            && !c.equals("java.util.Random")
                            && !c.startsWith("jdk.internal.util.random."))
                    .findFirst()
                    .map(effect::equals)
                    .orElse(false));
        }

        /** The value whose top bit is Vellum's next flip (CR 705.2). */
        private int uncalledFlip() {
            if (flips == null) {
                throw new Unsupported("a coin flip, and the dump has no trace of Vellum's flips");
            }
            JsonObject flip = flips.poll();
            if (flip == null) {
                throw new StepFailed("Forge flips a coin Vellum did not flip");
            }
            return flip.get("won").getAsBoolean() ? Integer.MIN_VALUE : 0;
        }

        /**
         * The value that makes {@code nextInt(sides)} come up as Vellum's next roll (CR 706.2).
         * {@link Random#nextInt(int)} takes {@code u}, the top 31 bits, as {@code u % sides} for
         * most dice, and as {@code (sides * u) >> 31} for a die whose sides are a power of two.
         * A die with other sides than Vellum's comes up otherwise, which the scenario's
         * assertions then report.
         */
        private int roll() {
            if (rolls == null) {
                throw new Unsupported("a die roll, and the dump has no trace of Vellum's rolls");
            }
            JsonObject roll = rolls.poll();
            if (roll == null) {
                throw new StepFailed("Forge rolls a die Vellum did not roll");
            }
            long sides = roll.get("sides").getAsLong();
            long result = roll.get("result").getAsLong() - 1;
            long u = (sides & (sides - 1)) == 0 ? (result << 31) / sides : result;
            return (int) (u << 1);
        }
    }

    /** Loads a GameState on the calling thread: applyToGame would hand it to Forge's executor. */
    static final class Setup extends GameState {
        void apply(Game game) {
            applyGameOnThread(game);
            // GameState gives a Room the doors its line names, and leaves one with neither as it
            // is in every other zone, with both halves (CR 709.4).
            for (Card card : game.getCardsIn(ZoneType.Battlefield)) {
                card.updateRooms();
            }
        }
    }

    /** One scenario: its game, its script and what happened. */
    static final class Run {
        // Purposes of Vellum's choices that Forge is known not to ask in some scenarios: it
        // declares no attack when nothing can attack, decides replacement order itself, and so
        // on. An answer with one of these purposes that is still next at priority is skipped
        // over by the next step's handler. Any other purpose left over at priority is a choice
        // that no handler took, so the scenario fails instead of Forge's AI answering it.
        private static final Set<String> UNASKED_PURPOSES = Set.of(
                "attack", "block", "replace", "look", "unless-pays", "may-pay", "color", "choose", "trigger-order",
                "arrange", "may", "may-search", "fight", "sacrifice", "surveil", "retarget", "change-target", "target", "scry", "fateseal",
                "learn", "search", "miracle", "pile-order", "explore", "resolving-mana-color", "combat-damage",
                // Forge searches every zone of a "library and/or graveyard" search at once.
                "search-zone");

        // A scenario that has not finished after this many steps of Forge's game loop is stuck.
        private static final int MAX_LOOP_STEPS = 20000;

        final JsonObject scenario;
        final List<JsonObject> steps = new ArrayList<>();
        final List<String> failures = new ArrayList<>();
        String firstFailureKind;
        final List<String> notes = new ArrayList<>();
        Game game;
        int next;

        enum Mode { PLAY, RESOLVE, ADVANCE }

        Mode mode = Mode.PLAY;
        // While resolving: the stack entry that has to leave the stack.
        SpellAbilityStackInstance resolving;
        SpellAbility scriptedAuction;
        int resolveStackLimit;
        /** What is left of the counters that the resolving object distributes, by permanent. */
        List<JsonObject> shares = new ArrayList<>();
        /**
         * How many counters of each kind the resolving ability moves ("move one or more counters
         * from this creature"): its `counter` and `n`, or `n` alone where there is one kind.
         */
        List<JsonObject> moved = new ArrayList<>();
        // While advancing: the turn, phase, and maximum stack size to reach.
        int advanceTurn;
        PhaseType advancePhase;
        int advanceStackLimit;
        // The turn was past the phase as the advance began, so it waits for an additional one.
        boolean advanceAgain;
        // The player Vellum asked at that priority, at whose priority Forge stops too, or -1.
        int advanceDecider = -1;
        // Why Forge may be unable to pay for the spell or ability being played, or null.
        String paymentDoubt;
        /** The turn in which each seat declined to assign combat damage as though unblocked. */
        final Map<Integer, Integer> declinedUnblocked = new java.util.HashMap<>();
        // Where the last priority pass of the scenario was taken.
        int passTurn = -1;
        PhaseType passPhase;
        // How many objects the stack held when that pass was given.
        int passStack;
        // Whether the game has stopped at a priority decision a step asked for (after a Resolve
        // or an AdvanceTo), where asserts apply even if passing is all the player can do.
        boolean stopped;
        // How many objects Vellum has on the stack at its opening priority decision.
        int openingStack;
        // The script's answer to a target requested by the opening stack, if any.
        int setupTarget;

        // Vellum's coin flips and die rolls, in order, and the random source that replays them.
        final java.util.ArrayDeque<JsonObject> flips = new java.util.ArrayDeque<>();
        final java.util.ArrayDeque<JsonObject> rolls = new java.util.ArrayDeque<>();
        FlipRandom random;
        // The keyword cost (offspring) of the spell being cast, which Forge asks about as it casts.
        String keywordCost;
        // How many times replicate, multikicker or squad was paid for the spell being cast, read before
        // targets and consumed when Forge calls `chooseNumberForKeywordCost`.
        Integer pendingReplicate;
        // The cards the cast being played splices onto its spell (CR 702.47a), in order.
        List<String> splicing = List.of();
        // Whether the spell being played has cards spliced onto it by the script.
        boolean splicedCast;
        // The mana sources Vellum tapped to pay for the spell or ability being played, by name.
        JsonArray taps;
        // The mana of each color Vellum's payment plan left in the pool.
        JsonArray keepMana;
        // The color the trace records for the source being tapped, whose ability asks for one as
        // it resolves.
        String tappedColor;
        ExilePayment exilePayment;
        ArrayDeque<JsonObject> returnPayment;
        ArrayDeque<JsonObject> sacrificePayment;
        ArrayDeque<JsonObject> conspirePayment;
        TypeSelection typeSelection;

        record ExilePayment(JsonArray delve, ArrayDeque<JsonObject> exile) {}
        record TypeSelection(SpellAbility ability, Map<String, Card> byType) {}

        Run(JsonObject scenario) {
            this.scenario = scenario;
            setupTarget = scenario.has("setup_target") ? scenario.get("setup_target").getAsInt() : -1;
            openingStack = scenario.has("opening_stack") ? scenario.get("opening_stack").getAsInt() : 0;
            for (JsonElement step : scenario.getAsJsonArray("steps")) {
                steps.add(step.getAsJsonObject());
            }
        }

        /**
         * GameState moves each setup permanent onto the battlefield, so Forge would count it among
         * those that entered this turn. Vellum's setup permanents were there before the turn. The
         * first reset moves the list to last turn's and the second forgets it.
         */
        void forgetSetupArrivals() {
            for (Player owner : game.getPlayers()) {
                owner.getZone(ZoneType.Battlefield).resetCardsAddedThisTurn();
                owner.getZone(ZoneType.Battlefield).resetCardsAddedThisTurn();
            }
        }

        /**
         * Counts the main phases that began before the setup. Forge counts them only as it begins
         * them, so a game set up in or after a main phase would take its second one for its first
         * and miss what triggers there, such as survival.
         */
        void countSetupMainPhases() {
            PhaseHandler phases = game.getPhaseHandler();
            PhaseType start = phases.getPhase();
            if (start.isBefore(PhaseType.MAIN1)) {
                return;
            }
            try {
                java.lang.reflect.Field count = PhaseHandler.class.getDeclaredField("nMainsThisTurn");
                count.setAccessible(true);
                count.setInt(phases, start.isBefore(PhaseType.MAIN2) ? 1 : 2);
            } catch (ReflectiveOperationException e) {
                throw new IllegalStateException("Forge no longer counts main phases this way", e);
            }
        }

        /**
         * GameState checks state-based actions before it registers the triggers and replacement
         * effects of the cards it loads, so an unattached Aura goes to its owner's graveyard
         * (CR 704.5m) without its "put into a graveyard from the battlefield" trigger, or where
         * a disturbed Aura would be exiled instead. Puts each one back, for Forge's next
         * state-based actions to move with both in place.
         */
        void returnUnattachedAuras() {
            for (String line : scenario.get("state").getAsString().split("\n")) {
                if (!line.matches("p\\dbattlefield=.+")) {
                    continue;
                }
                Player owner = game.getPlayers().get(line.charAt(1) - '0');
                for (String entry : line.substring(line.indexOf('=') + 1).split(";")) {
                    if (entry.contains("|Attach")) {
                        continue;
                    }
                    String name = entry.split("\\|")[0];
                    long listed = Arrays.stream(line.substring(line.indexOf('=') + 1).split(";"))
                            .filter(other -> other.split("\\|")[0].equals(name))
                            .count();
                    if (owner.getCardsIn(ZoneType.Battlefield).stream()
                            .filter(other -> other.getName().equals(name))
                            .count() >= listed) {
                        continue;
                    }
                    for (Card card : new ArrayList<>(owner.getCardsIn(ZoneType.Graveyard))) {
                        if (!card.getName().equals(name)) {
                            continue;
                        }
                        boolean transformed = entry.contains("|Transformed");
                        if (transformed) {
                            card.setBackSide(true);
                            card.setState(CardStateName.Backside, true);
                        }
                        if (card.isAura()) {
                            owner.getZone(ZoneType.Graveyard).remove(card);
                            owner.getZone(ZoneType.Battlefield).add(card);
                            game.getTriggerHandler().resetActiveTriggers();
                            // Leaves-the-battlefield triggers look back at this (CR 603.10).
                            game.copyLastState();
                            break;
                        }
                        if (transformed) {
                            card.setBackSide(false);
                            card.setState(CardStateName.Original, true);
                        }
                    }
                }
            }
        }

        /** Marks setup permanents with `"sick": true` as summoning-sick (CR 302.6). */
        void applySickSetup() {
            if (!scenario.has("sick")) {
                return;
            }
            for (JsonElement element : scenario.getAsJsonArray("sick")) {
                JsonObject entry = element.getAsJsonObject();
                Player owner = player(entry);
                String name = entry.get("card").getAsString();
                for (Card card : owner.getCardsIn(ZoneType.Battlefield)) {
                    if (card.getName().equals(name) && !card.hasSickness()) {
                        card.setSickness(true);
                        break;
                    }
                }
            }
        }

        /**
         * The setup both imprints and remembers the cards a permanent exiled, since scripts read
         * one list or the other. A script that offers its imprinted cards that are not remembered,
         * as Knowledge Pool's does, remembers only the spell it is exiling, so it must start with
         * none remembered. One that returns the cards exiled with it that are not imprinted, as
         * Mirror of Life Trapping's does, imprints only the card it is exiling, so it must start
         * with none imprinted.
         */
        private void forgetRememberedImprints() {
            for (Card card : game.getCardsIn(ZoneType.Battlefield)) {
                if (card.getSVars().values().stream().anyMatch(svar -> svar.contains("IsImprinted+!IsRemembered"))) {
                    card.clearRemembered();
                }
                if (card.getSVars().values().stream().anyMatch(svar -> svar.contains("ExiledWithSource+!IsImprinted"))) {
                    card.clearImprintedCards();
                }
            }
        }

        /**
         * A permanent that enters is marked as one that hasn't attacked, blocked or been blocked
         * since any player's last upkeep. The setup puts permanents down without that, so each
         * would read as having done all three until its next upkeep, as Wiitigo asks.
         */
        private void forgetEarlierCombats() {
            for (Card card : game.getCardsIn(ZoneType.Battlefield)) {
                for (Player each : game.getPlayers()) {
                    card.getDamageHistory().setNotAttackedSinceLastUpkeepOf(each);
                    card.getDamageHistory().setNotBlockedSinceLastUpkeepOf(each);
                    card.getDamageHistory().setNotBeenBlockedSinceLastUpkeepOf(each);
                }
            }
        }

        /**
         * Marks the colors that a player circled on a card as they built their deck (CR 207.5),
         * which a decklist of Forge's says and its GameState does not.
         */
        void applyDeckColors() {
            if (!scenario.has("deck_colors")) {
                return;
            }
            for (JsonElement element : scenario.getAsJsonArray("deck_colors")) {
                JsonObject entry = element.getAsJsonObject();
                ZoneType zone = ZoneType.smartValueOf(entry.get("zone").getAsString());
                String name = entry.get("card").getAsString();
                List<String> colors = new ArrayList<>();
                entry.getAsJsonArray("colors").forEach(color -> colors.add(color.getAsString()));
                int place = entry.get("place").getAsInt();
                Card marked = null;
                for (Card card : player(entry).getCardsIn(zone)) {
                    if (card.getName().equals(name) && place-- == 0) {
                        marked = card;
                        break;
                    }
                }
                if (marked == null) {
                    throw new Unsupported("no " + name + " in the " + zone + " to mark");
                }
                marked.setMarkedColors(ColorSet.fromNames(colors));
            }
        }

        /**
         * GameState checks state-based actions before the replacement effects of the permanents
         * it loads apply, so a setup creature with toughness 0 goes to its owner's graveyard
         * where Samurai of the Pale Curtain would exile it.
         */
        void refuseReplacedSetupDeath() {
            int loaded = 0;
            for (String line : scenario.get("state").getAsString().split("\n")) {
                int equals = line.indexOf('=');
                if (equals > 0 && equals + 1 < line.length() && line.substring(0, equals).endsWith("battlefield")) {
                    loaded += line.split(";").length;
                }
            }
            CardCollectionView left = game.getCardsIn(ZoneType.Battlefield);
            if (left.size() < loaded && left.anyMatch(card -> card.getReplacementEffects().anyMatch(effect ->
                    effect.getParamOrDefault("Destination", "").contains("Graveyard")))) {
                throw new Unsupported("a setup permanent that dies as Forge loads it, beside a "
                        + "replacement effect of its move to a graveyard");
            }
        }

        /**
         * GameState puts a battle on the battlefield without the replacement that chooses its
         * protector, so each one gets the protector Vellum's scenario setup gives it: the first
         * opponent for a Siege, its controller for any other battle (CR 310.11a).
         */
        void protectBattles() {
            for (Player owner : game.getPlayers()) {
                for (Card card : owner.getCardsIn(ZoneType.Battlefield)) {
                    if (card.isBattle() && card.getProtectingPlayer() == null) {
                        Player protector = card.getType().hasSubtype("Siege")
                                ? card.getController().getOpponents().get(0)
                                : card.getController();
                        card.setProtectingPlayer(protector);
                    }
                }
            }
        }

        /**
         * GameState leaves out a card the Forge build has no script for, such as one of a set
         * newer than the pinned commit, so no scenario that opens with it can be played.
         */
        void refuseMissingCards(List<String> state) {
            for (String line : state) {
                if (!line.matches("p\\d(hand|graveyard|exile|library|command|sideboard|battlefield)=.+")) {
                    continue;
                }
                for (String entry : line.substring(line.indexOf('=') + 1).split(";")) {
                    String name = entry.split("\\|")[0];
                    if (name.isEmpty() || name.startsWith("t:")) {
                        continue;
                    }
                    StaticData data = StaticData.instance();
                    if (name.startsWith("T:")) {
                        // A token by the name of its script.
                        if (!data.getAllTokens().containsRule(name.substring(2))) {
                            throw new Unsupported("the Forge build has no token script " + name.substring(2));
                        }
                        continue;
                    }
                    data.attemptToLoadCard(name);
                    if (data.getCommonCards().getCard(name) == null && data.getVariantCards().getCard(name) == null) {
                        throw new Unsupported("the Forge build has no card script for " + name);
                    }
                }
            }
        }

        JsonObject play() {
            JsonObject result = new JsonObject();
            result.addProperty("card", scenario.get("card").getAsString());
            result.addProperty("name", scenario.get("name").getAsString());
            try {
                game = newGame();
                random = new FlipRandom(scenario.get("seed").getAsLong(), scenario.has("rolls") ? rolls : null,
                        scenario.has("flips") ? flips : null);
                MyRandom.setRandom(random);
                if (scenario.has("flips")) {
                    for (JsonElement flip : scenario.getAsJsonArray("flips")) {
                        flips.add(flip.getAsJsonObject());
                    }
                }
                if (scenario.has("rolls")) {
                    for (JsonElement roll : scenario.getAsJsonArray("rolls")) {
                        rolls.add(roll.getAsJsonObject());
                    }
                }
                List<String> state = List.of(scenario.get("state").getAsString().split("\n"));
                refuseMissingCards(state);
                Setup setup = new Setup();
                setup.parse(state);
                setup.apply(game);
                forgetRememberedImprints();
                forgetEarlierCombats();
                applyDeckColors();
                returnUnattachedAuras();
                game.getAction().checkStateEffects(true);
                refuseReplacedSetupDeath();
                forgetSetupArrivals();
                countSetupMainPhases();
                applySickSetup();
                protectBattles();
                applyCommanderSetup();
                applyRingSetup();
                applyRadSetup();
                applyAnteSetup();
                applyAttractionSetup();
                applySheetSetup();
                applyDraftSetup();
                if (scenario.has("day_night")) {
                    // Forge keeps day and night as a Boolean that is true at night.
                    game.setDayTime(scenario.get("day_night").getAsString().equals("night"));
                }
                PhaseType start = game.getPhaseHandler().getPhase();
                if (start.isAfter(PhaseType.MAIN1) && start.isBefore(PhaseType.MAIN2) && game.getCombat() == null) {
                    // A game set up during combat needs the combat its beginning step creates.
                    game.getPhaseHandler().setCombat(new Combat(game.getPhaseHandler().getPlayerTurn()));
                }
                countSetupMainPhases(start);
                game.getPhaseHandler().onStackResolved();
                stopped = true;
                PhaseHandler phases = game.getPhaseHandler();
                int loopSteps = 0;
                while (!game.isGameOver()) {
                    phases.mainLoopStep();
                    if (++loopSteps > MAX_LOOP_STEPS) {
                        throw new StepFailed("stuck before step " + next + ": " + describeNext());
                    }
                }
                finishTypeSelection();
                // The game is over: the remaining steps can only be asserts about the end.
                while (next < steps.size()) {
                    JsonObject step = steps.get(next++);
                    if (!step.get("op").getAsString().equals("assert")) {
                        throw new StepFailed("the game ended before step " + (next - 1) + ": " + step);
                    }
                    // Forge takes a player's cards out of the game when they lose, as CR 800.4a
                    // has only in multiplayer games, so their zones can't be counted.
                    JsonObject assertion = step.getAsJsonObject("assertion");
                    if (assertion.get("assert").getAsString().equals("Count") && player(assertion).hasLost()) {
                        notes.add("unchecked after p" + seat(player(assertion)) + " lost: " + assertion);
                        continue;
                    }
                    check(step);
                }
            } catch (ScriptDone done) {
                // Every step played.
            } catch (Unsupported e) {
                if (!classifyFailures(scenario) || failures.isEmpty()) {
                    result.addProperty("status", "unsupported");
                    result.addProperty("reason", e.getMessage());
                    result.add("notes", strings(notes));
                    return result;
                }
            } catch (StepFailed e) {
                recordFailure("script", e.getMessage());
            } catch (Throwable t) {
                recordFailure("crash", "Forge threw " + t);
                notes.add(stackTrace(t));
            }
            if (game != null) {
                JsonObject finalState = finalState();
                result.add("final", finalState);
                compareFinal(finalState);
            }
            result.addProperty("status", failures.isEmpty() ? "pass" : "fail");
            result.add("failures", strings(failures));
            if (classifyFailures(scenario) && firstFailureKind != null) {
                result.addProperty("failure_kind", firstFailureKind);
            }
            result.add("notes", strings(notes));
            return result;
        }

        private void recordFailure(String kind, String message) {
            if (failures.isEmpty()) {
                firstFailureKind = kind;
            }
            failures.add(message);
        }

        /**
         * A Commander game's setup that GameState cannot say: how many times each player has cast
         * their commander (CR 903.8), the commander damage each has been dealt (CR 903.10a) and the
         * color each chose for a commander that asks for one (CR 903.4b), which
         * Player.initCommanderColor records the same way.
         */
        private void applyCommanderSetup() {
            if (!scenario.has("commander")) {
                return;
            }
            JsonObject extras = scenario.getAsJsonObject("commander");
            JsonArray casts = extras.getAsJsonArray("casts");
            for (int seat = 0; seat < casts.size(); seat++) {
                Card commander = commanderOf(seat);
                for (int i = 0; i < casts.get(seat).getAsInt(); i++) {
                    game.getRegisteredPlayers().get(seat).incCommanderCast(commander);
                }
            }
            for (JsonElement entry : extras.getAsJsonArray("damage")) {
                JsonArray dealt = entry.getAsJsonArray();
                game.getRegisteredPlayers().get(dealt.get(0).getAsInt())
                        .addCommanderDamage(commanderOf(dealt.get(1).getAsInt()), dealt.get(2).getAsInt());
            }
            if (extras.has("colors")) {
                JsonArray colors = extras.getAsJsonArray("colors");
                for (int seat = 0; seat < colors.size(); seat++) {
                    String color = colors.get(seat).getAsString();
                    if (color.isEmpty()) {
                        continue;
                    }
                    for (Card commander : game.getRegisteredPlayers().get(seat).getCommanders()) {
                        if (commander.getRules().getAddsWildCardColor()) {
                            commander.setChosenColors(List.of(color));
                        }
                    }
                }
                game.getAction().checkStaticAbilities();
            }
        }

        /**
         * Gives each seat the Ring's abilities up to its level, the count of temptations Forge
         * keeps, and its Ring-bearer, a permanent of theirs found by name.
         */
        private void applyRingSetup() {
            if (!scenario.has("ring")) {
                return;
            }
            JsonArray seats = scenario.getAsJsonArray("ring");
            for (int seat = 0; seat < seats.size(); seat++) {
                JsonObject ring = seats.get(seat).getAsJsonObject();
                Player p = game.getRegisteredPlayers().get(seat);
                int level = ring.get("level").getAsInt();
                for (int l = 1; l <= level; l++) {
                    p.setRingLevel(l);
                }
                p.setNumRingTemptedYou(level);
                if (ring.has("bearer") && !ring.get("bearer").isJsonNull()) {
                    String name = ring.get("bearer").getAsString();
                    Card bearer = p.getCardsIn(ZoneType.Battlefield).stream()
                            .filter(c -> c.getName().equals(name))
                            .findFirst()
                            .orElseThrow(() -> new StepFailed("p" + p + " has no " + name + " to bear the Ring"));
                    p.setRingBearer(bearer);
                }
            }
        }

        /**
         * Gives each seat its starting rad counters. GameState's `counters` line gives counters
         * without the parameters of an event, which Forge reads for rad counters alone, to find
         * the set whose Radiation picture it shows.
         */
        private void applyRadSetup() {
            if (!scenario.has("rad")) {
                return;
            }
            JsonArray seats = scenario.getAsJsonArray("rad");
            for (int seat = 0; seat < seats.size(); seat++) {
                int count = seats.get(seat).getAsInt();
                if (count > 0) {
                    game.getRegisteredPlayers().get(seat).addCounterInternal(
                            CounterEnumType.RAD, count, null, false, null, AbilityKey.newMap());
                }
            }
        }

        private Card commanderOf(int seat) {
            List<Card> commanders = game.getRegisteredPlayers().get(seat).getCommanders();
            if (commanders.isEmpty()) {
                throw new StepFailed("p" + seat + " has no commander in Forge");
            }
            return commanders.get(0);
        }

        /**
         * What each seat noted as it drafted. Forge reads each card's notes under its name:
         * colors as lower-case names split by commas, names and removed cards split by
         * semicolons, numbers and players by commas.
         */
        private void applyDraftSetup() {
            if (!scenario.has("draft_notes")) {
                return;
            }
            for (int seat = 0; seat < game.getRegisteredPlayers().size(); seat++) {
                java.util.Map<String, String> notes = new java.util.HashMap<>();
                JsonElement records = scenario.getAsJsonArray("draft_notes").get(seat);
                if (records.isJsonArray()) {
                    records.getAsJsonArray().forEach(record -> noteDraft(record.getAsJsonObject(), notes));
                    java.util.Set<Card> exiled = new java.util.HashSet<>();
                    Player owner = game.getRegisteredPlayers().get(seat);
                    records.getAsJsonArray().forEach(record -> noteExiled(record.getAsJsonObject(), owner, exiled));
                }
                game.getRegisteredPlayers().get(seat).setDraftNotes(notes);
            }
        }

        /**
         * The keywords printed on the creature card `name` among those that Animus of Predation
         * lends, as Forge's note for it holds them. A variant such as "Hexproof:Card.White:white"
         * stays as it is printed.
         */
        private java.util.List<String> keywordsForAnimus(String name) {
            java.util.Set<String> lent = java.util.Set.of("Flying", "First Strike", "Double Strike",
                    "Deathtouch", "Haste", "Hexproof", "Indestructible", "Lifelink", "Menace",
                    "Reach", "Vigilance");
            forge.item.PaperCard card = StaticData.instance().getCommonCards().getCard(name);
            if (card == null) {
                throw new StepFailed("Forge has no card " + name + " to remove from the draft");
            }
            java.util.List<String> found = new java.util.ArrayList<>();
            if (!card.getRules().getMainPart().getType().isCreature()) {
                return found;
            }
            for (String keyword : card.getRules().getMainPart().getKeywords()) {
                if (lent.contains(keyword.split(":")[0])) {
                    found.add(keyword);
                }
            }
            return found;
        }

        /**
         * The cards `owner` exiled before the game with the record's card, such as Arcane Savant. The
         * exporter lists them in the owner's exile zone, and Forge notes each by its id under the
         * name of the card that exiled it, written without spaces: "CallerOfTheUntamed". `noted` has
         * the cards that earlier records took.
         */
        private void noteExiled(JsonObject record, Player owner, java.util.Set<Card> noted) {
            StringBuilder key = new StringBuilder();
            for (String word : record.get("card").getAsString().split(" ")) {
                if (!word.isEmpty()) {
                    key.append(Character.toUpperCase(word.charAt(0))).append(word.substring(1));
                }
            }
            for (JsonElement name : record.getAsJsonArray("exiled")) {
                Card exiled = null;
                for (Card card : owner.getCardsIn(ZoneType.Exile)) {
                    if (exiled == null && !noted.contains(card) && named(card, name.getAsString())) {
                        exiled = card;
                    }
                }
                if (exiled == null) {
                    throw new StepFailed(owner + " has no " + name + " exiled before the game");
                }
                noted.add(exiled);
                owner.addNoteForName(key.toString(), "Id:" + exiled.getId());
            }
        }

        /**
         * Puts one record of a seat's notes under its card's name. Forge's note for a card holds
         * only the one kind of thing that card reads, so a record gives whichever it has.
         */
        private void noteDraft(JsonObject noted, java.util.Map<String, String> notes) {
            String card = noted.get("card").getAsString();
            String colors = noted.get("colors").getAsString();
            if (!colors.isEmpty()) {
                notes.put(card, colors.replace(' ', ','));
            }
            java.util.List<String> names = new java.util.ArrayList<>();
            noted.getAsJsonArray("names").forEach(name -> names.add(name.getAsString()));
            if (!names.isEmpty()) {
                notes.put(card, String.join(";", names));
            }
            int removed = noted.get("removed").getAsInt();
            if (removed > 0) {
                notes.put(card, String.join(";", java.util.Collections.nCopies(removed, "card")));
            }
            int highest = noted.get("highest").getAsInt();
            if (highest > 0) {
                notes.put(card, Integer.toString(highest));
            }
            java.util.List<String> types = new java.util.ArrayList<>();
            noted.getAsJsonArray("creature_types").forEach(type -> types.add(type.getAsString()));
            if (!types.isEmpty()) {
                notes.put(card, String.join(",", types));
            }
            java.util.Set<String> keywords = new java.util.TreeSet<>();
            noted.getAsJsonArray("removed_face_up")
                    .forEach(name -> keywords.addAll(keywordsForAnimus(name.getAsString())));
            if (!keywords.isEmpty()) {
                notes.put(card, String.join(",", keywords));
            }
            if (noted.get("guessed").getAsBoolean()) {
                // Forge asks only whether the note says anything: it holds the name guessed.
                notes.put(card, "guessed");
            }
            int players = noted.get("players").getAsInt();
            java.util.List<String> tracked = new java.util.ArrayList<>();
            for (int other = 0; other < game.getRegisteredPlayers().size(); other++) {
                if ((players & (1 << other)) != 0) {
                    tracked.add(game.getRegisteredPlayers().get(other).toString());
                }
            }
            if (!tracked.isEmpty()) {
                notes.put(card, String.join(",", tracked));
            }
        }

        /**
         * Deals each player's Attraction deck, top first, and the Attractions they have opened, in the
         * exact printings of the scenario. GameState has no line for that deck, and finds only cards
         * with a traditional back.
         */
        private void applyAttractionSetup() {
            dealAttractions("attractions", ZoneType.AttractionDeck);
            dealAttractions("opened", ZoneType.Battlefield);
        }

        /**
         * Gives each player exactly the sticker sheets of the scenario, in its order. Forge would
         * choose three of a registered deck's sheets at random, so they go straight into the zone.
         */
        private void applySheetSetup() {
            if (!scenario.has("sheets")) {
                return;
            }
            JsonArray seats = scenario.getAsJsonArray("sheets");
            for (int seat = 0; seat < seats.size(); seat++) {
                Player owner = game.getRegisteredPlayers().get(seat);
                for (JsonElement element : seats.get(seat).getAsJsonArray()) {
                    String name = element.getAsString();
                    forge.item.PaperCard paper = StaticData.instance().getVariantCards().getAllCards(name).stream()
                            .filter(printed -> printed.getEdition().equals("SUNF"))
                            .findFirst()
                            .orElseThrow(() -> new Unsupported("Forge has no sticker sheet " + name));
                    Card card = Card.fromPaperCard(paper, owner);
                    card.setGameTimestamp(game.getNextTimestamp());
                    owner.getZone(ZoneType.StickerSheets).add(card);
                }
            }
        }

        private void dealAttractions(String key, ZoneType zone) {
            if (!scenario.has(key)) {
                return;
            }
            JsonArray seats = scenario.getAsJsonArray(key);
            for (int seat = 0; seat < seats.size(); seat++) {
                Player owner = game.getRegisteredPlayers().get(seat);
                for (JsonElement element : seats.get(seat).getAsJsonArray()) {
                    JsonObject wanted = element.getAsJsonObject();
                    String name = wanted.get("name").getAsString();
                    String number = wanted.get("number").getAsString();
                    forge.item.PaperCard paper = StaticData.instance().getVariantCards().getAllCards(name).stream()
                            .filter(printed -> printed.getEdition().equals(wanted.get("set").getAsString())
                                    && printed.getCollectorNumber().equals(number))
                            .findFirst()
                            .orElseThrow(() -> new Unsupported("Forge has no printing " + number + " of " + name));
                    Card card = Card.fromPaperCard(paper, owner);
                    card.setGameTimestamp(game.getNextTimestamp());
                    owner.getZone(zone).add(card);
                }
            }
        }

        /**
         * Moves the cards that start in the ante zone there. GameState has no line for that zone, so
         * the exporter lists them last in their owner's exile zone.
         */
        private void applyAnteSetup() {
            if (!scenario.has("ante")) {
                return;
            }
            JsonArray seats = scenario.getAsJsonArray("ante");
            for (int seat = 0; seat < seats.size(); seat++) {
                Player owner = game.getRegisteredPlayers().get(seat);
                for (JsonElement name : seats.get(seat).getAsJsonArray()) {
                    Card anted = null;
                    for (Card card : owner.getCardsIn(ZoneType.Exile)) {
                        if (named(card, name.getAsString())) {
                            anted = card;
                        }
                    }
                    if (anted == null) {
                        throw new StepFailed("p" + seat + " has no " + name + " to start in the ante zone");
                    }
                    owner.getZone(ZoneType.Exile).remove(anted);
                    owner.getZone(ZoneType.Ante).add(anted);
                }
            }
        }

        /**
         * Each player's life, command zone, ante, commander damage and whether they have left the game
         * (CR 800.4a), in seat order. Vellum's dump carries the same shape under `final`.
         */
        JsonObject finalState() {
            JsonArray seats = new JsonArray();
            for (Player p : game.getRegisteredPlayers()) {
                JsonObject out = new JsonObject();
                out.addProperty("life", p.getLife());
                List<String> command = new ArrayList<>();
                for (Card card : p.getCardsIn(ZoneType.Command)) {
                    // Forge keeps effect cards (a commander's replacement effect) there too.
                    if (card.isCommander()) {
                        command.add(card.getName());
                    }
                }
                java.util.Collections.sort(command);
                out.add("command", strings(command));
                List<String> ante = new ArrayList<>();
                for (Card card : p.getCardsIn(ZoneType.Ante)) {
                    ante.add(card.getName());
                }
                java.util.Collections.sort(ante);
                out.add("ante", strings(ante));
                JsonArray damage = new JsonArray();
                for (Player owner : game.getRegisteredPlayers()) {
                    for (Card commander : owner.getCommanders()) {
                        int dealt = p.getCommanderDamage(commander);
                        if (dealt > 0) {
                            JsonObject entry = new JsonObject();
                            entry.addProperty("commander", seat(owner));
                            entry.addProperty("damage", dealt);
                            damage.add(entry);
                        }
                    }
                }
                out.add("commander_damage", damage);
                out.addProperty("left", p.hasLost());
                seats.add(out);
            }
            JsonObject state = new JsonObject();
            state.add("players", seats);
            return state;
        }

        /** Adds a failure for each field of Forge's final state that differs from Vellum's. */
        private void compareFinal(JsonObject forge) {
            if (!scenario.has("final")) {
                return;
            }
            JsonArray expected = scenario.getAsJsonObject("final").getAsJsonArray("players");
            JsonArray actual = forge.getAsJsonArray("players");
            for (int seat = 0; seat < expected.size(); seat++) {
                JsonObject want = expected.get(seat).getAsJsonObject();
                JsonObject got = actual.get(seat).getAsJsonObject();
                for (String field : List.of("life", "command", "ante", "commander_damage", "left")) {
                    if (want.has(field) && !want.get(field).equals(got.get(field))) {
                        recordFailure("disagreement", "final state of p" + seat + " " + field + ": Vellum has " + want.get(field)
                                + ", Forge has " + got.get(field));
                    }
                }
            }
        }

        private Game newGame() {
            List<RegisteredPlayer> players = new ArrayList<>();
            // The exporter says how many seats the game has (2 to 6), in turn order: Forge's
            // registered players are seated in the order they are listed.
            int seats = scenario.has("players") ? scenario.get("players").getAsInt() : 2;
            for (int seat = 0; seat < seats; seat++) {
                players.add(new RegisteredPlayer(new Deck()).setPlayer(new ScriptedLobbyPlayer("p" + seat, this)));
            }
            // In a game between teams, the team of each seat (CR 808). Without one, Forge treats
            // every player as their own team.
            if (scenario.has("teams")) {
                JsonArray teams = scenario.getAsJsonArray("teams");
                for (int seat = 0; seat < seats; seat++) {
                    players.get(seat).setTeamNumber(teams.get(seat).getAsInt());
                }
            }
            boolean commander = scenario.has("commander");
            GameRules rules = new GameRules(commander ? GameType.Commander : GameType.Constructed);
            rules.setPlayForAnte(scenario.has("ante"));
            if (commander) {
                // CR 903.10a: Forge loses a player to 21 commander damage only with this variant.
                rules.setAppliedVariants(java.util.EnumSet.of(GameType.Commander));
            }
            if (commander) {
                // CR 903.7: "each player sets their life total to 40". Cards read the starting total.
                players.forEach(player -> player.setStartingLife(40));
            }
            Match match = new Match(rules, players, "Vellum");
            Game created = new Game(players, rules, match);
            created.setAge(GameStage.Play);
            created.EXPERIMENTAL_RESTORE_SNAPSHOT = false;
            return created;
        }

        // ---- The script ----

        // By the registered players: Forge drops a player who has lost from getPlayers().
        int seat(Player player) {
            return game.getRegisteredPlayers().indexOf(player);
        }

        Player player(JsonObject object) {
            return game.getRegisteredPlayers().get(object.get("player").getAsInt());
        }

        String describeNext() {
            return next < steps.size() ? steps.get(next).toString() : "(end)";
        }

        /** Checks the asserts at the head of the script; throws ScriptDone at its end. */
        void checkAsserts() {
            while (next < steps.size() && op(steps.get(next)).equals("assert")) {
                check(steps.get(next++));
            }
            if (next >= steps.size()) {
                throw new ScriptDone();
            }
        }

        static String op(JsonObject step) {
            return step.get("op").getAsString();
        }

        /** The first step after any asserts at the head of the script, or null at its end. */
        JsonObject peekPastAsserts() {
            for (int i = next; i < steps.size(); i++) {
                if (!op(steps.get(i)).equals("assert")) {
                    return steps.get(i);
                }
            }
            return null;
        }

        boolean isAnswer(JsonObject step, Player player, Set<String> kinds) {
            return step != null
                    && op(step).equals("answer")
                    && step.get("player").getAsInt() == seat(player)
                    && kinds.contains(step.get("kind").getAsString());
        }

        /**
         * Whether `step` answers a question of `player`'s whose prompt is for `purpose`, as
         * Vellum's trace names it: a kind says only the form of the answer.
         */
        boolean isAnswerFor(JsonObject step, Player player, String purpose) {
            return step != null
                    && op(step).equals("answer")
                    && step.get("player").getAsInt() == seat(player)
                    && step.has("purpose")
                    && !step.get("purpose").isJsonNull()
                    && purpose.equals(step.get("purpose").getAsString());
        }

        /**
         * At a question Forge asks `player` other than priority: if the script's next step (past
         * asserts) answers it, checks those asserts here, ends a Resolve and returns the pick;
         * otherwise returns null and the AI answers.
         */
        JsonObject take(Player player, Set<String> kinds, String question) {
            if (mode != Mode.ADVANCE && kinds.contains("Attacker")) {
                // Forge skips priority in some steps Vellum gives priority in (such as the
                // second combat damage step after first-strike damage, CR 510.4), leaving a
                // trailing Priority Pass before the next combat's Attacker answer.
                int skip = next;
                while (skip < steps.size() && isPriorityPass(steps.get(skip))) {
                    skip++;
                }
                if (skip > next && skip < steps.size() && isAnswer(steps.get(skip), player, kinds)) {
                    next = skip;
                }
            }
            if (mode == Mode.ADVANCE || !isAnswer(peekPastAsserts(), player, kinds)) {
                notes.add("unscripted: " + question + " for p" + seat(player) + " (AI answered)");
                return null;
            }
            checkAsserts();
            mode = Mode.PLAY;
            stopped = false;
            return steps.get(next++).getAsJsonObject("pick");
        }

        /**
         * Drops each "yes" to a "you may" that Forge never asked: its script does what the card
         * says without asking, as Bloodhall Ooze's counter. So too each "done" that taps nothing
         * more for convoke, improvise or waterbend, which Forge asks only when something can be.
         * A player with priority has resolved whatever asked, so the answer can't be asked
         * later. The comparisons check what Forge then did. While the spell or ability that the
         * script resolves is still on the stack, what follows is its answers, which Forge has
         * yet to ask for.
         */
        void skipUnaskedMay() {
            if (mode == Mode.RESOLVE && onStack(resolving)) {
                return;
            }
            for (int i = next; i < steps.size(); i++) {
                JsonObject step = steps.get(i);
                if (op(step).equals("assert")) {
                    continue;
                }
                if (!op(step).equals("answer") || !step.has("purpose") || step.get("purpose").isJsonNull()) {
                    return;
                }
                String kind = step.get("kind").getAsString();
                String purpose = step.get("purpose").getAsString();
                String pick = step.getAsJsonObject("pick").get("pick").getAsString();
                boolean may = kind.equals("YesNo") && purpose.equals("may") && pick.equals("Yes");
                boolean done = kind.equals("ManaPayment") && pick.equals("Done")
                        && Set.of("convoke", "improvise", "waterbend").contains(purpose);
                // "Choose up to two" with no legal mode: Forge asks nothing.
                boolean noModes = kind.equals("Mode") && purpose.equals("modes") && pick.equals("Pass");
                // "You may have creatures you control assign their combat damage as though they
                // weren't blocked": Vellum asks as the spell resolves, and Forge as each
                // blocked creature deals its damage, so remember the no until then.
                boolean declinesUnblocked = kind.equals("YesNo") && purpose.equals("may") && pick.equals("No")
                        && offersAsUnblocked(step.get("player").getAsInt());
                if (declinesUnblocked) {
                    declinedUnblocked.put(step.get("player").getAsInt(), game.getPhaseHandler().getTurn());
                }
                if (!may && !done && !noModes && !declinesUnblocked) {
                    return;
                }
                notes.add("Forge never asked: " + step);
                steps.remove(i--);
            }
        }

        /** Whether a resolved spell lets the player at `seat` assign combat damage as though unblocked. */
        boolean offersAsUnblocked(int seat) {
            return game.getCardsIn(ZoneType.Command).stream()
                    .filter(card -> seat(card.getController()) == seat)
                    .flatMap(card -> card.getStaticAbilities().stream())
                    .anyMatch(ability -> ability.hasParam("Optional")
                            && ability.getParamOrDefault("Mode", "").contains("AssignCombatDamageAsUnblocked"));
        }

        /**
         * Leaves a pending advance in place as a trigger on the way to it takes its targets, as
         * a death trigger in combat damage does before an advance to the next turn: dropping
         * it would run the script's next step a turn early.
         */
        void playUnlessAdvancing() {
            if (mode != Mode.ADVANCE) {
                mode = Mode.PLAY;
            }
        }

        boolean isPriorityPass(JsonObject step) {
            return op(step).equals("answer")
                    && step.get("kind").getAsString().equals("Priority")
                    && step.getAsJsonObject("pick").get("pick").getAsString().equals("Pass");
        }

        /** Takes the next answer only if it is one that picks a card among `options`. */
        JsonObject takeFollowingAmong(Player player, Set<String> kinds, List<? extends GameObject> options) {
            if (next >= steps.size() || !isAnswer(steps.get(next), player, kinds)) {
                return null;
            }
            JsonObject pick = steps.get(next).getAsJsonObject("pick");
            if (!pick.has("card")) {
                return null;
            }
            String name = pick.get("card").getAsString();
            for (GameObject option : options) {
                if (option instanceof Card card && named(card, name)) {
                    next++;
                    return pick;
                }
            }
            return null;
        }

        /** Takes the next answer only if it is one of `kinds` for `purpose` (any, if null). */
        JsonObject takeFollowingFor(Player player, Set<String> kinds, String purpose) {
            if (next < steps.size() && isAnswer(steps.get(next), player, kinds)
                    && (purpose == null || isAnswerFor(steps.get(next), player, purpose))) {
                return steps.get(next++).getAsJsonObject("pick");
            }
            return null;
        }

        /** Takes the next answer only if it is one, without checking asserts first. */
        JsonObject takeFollowing(Player player, Set<String> kinds) {
            if (next < steps.size() && isAnswer(steps.get(next), player, kinds)) {
                return steps.get(next++).getAsJsonObject("pick");
            }
            return null;
        }

        /**
         * The pick of the first answer still to come whose prompt is for `purpose`, left in
         * place: for a choice Forge makes earlier than Vellum, as Forge picks a text change's kind
         * of word as a mode when the spell is cast and Vellum picks the word as it resolves.
         */
        JsonObject peekFor(Player player, String purpose) {
            for (int i = next; i < steps.size(); i++) {
                if (isAnswerFor(steps.get(i), player, purpose)) {
                    return steps.get(i).getAsJsonObject("pick");
                }
            }
            return null;
        }

        /** Answers a prompt of this purpose, checking intervening assertions while it is open. */
        JsonObject takeFor(Player player, String purpose) {
            if (mode == Mode.ADVANCE || !isAnswerFor(peekPastAsserts(), player, purpose)) {
                return null;
            }
            checkAsserts();
            mode = Mode.PLAY;
            stopped = false;
            return steps.get(next++).getAsJsonObject("pick");
        }

        /** Takes the next answer only if its prompt is for `purpose`, without checking asserts first. */
        /** The count of a cost paid any number of times: replicate, multikicker or squad. */
        JsonObject takeRepeatedCount(Player player) {
            for (String purpose : List.of("replicate", "multikicker", "squad")) {
                JsonObject count = takeFollowingFor(player, purpose);
                if (count != null) {
                    return count;
                }
            }
            return null;
        }

        JsonObject takeFollowingFor(Player player, String purpose) {
            if (next < steps.size() && isAnswerFor(steps.get(next), player, purpose)) {
                return steps.get(next++).getAsJsonObject("pick");
            }
            return null;
        }

        /**
         * How many times `player` repeats a process. Forge asks for the number once, and Vellum
         * asks after each time whether to repeat it again, so the answers are taken out of the
         * script.
         */
        int repetitions(Player player) {
            checkAsserts();
            mode = Mode.PLAY;
            stopped = false;
            int times = 0;
            for (int i = next; i < steps.size(); i++) {
                if (isAnswerFor(steps.get(i), player, "repeat")) {
                    String pick = steps.remove(i--).getAsJsonObject("pick").get("pick").getAsString();
                    if (!pick.equals("Yes")) {
                        break;
                    }
                    times++;
                }
            }
            return times;
        }

        /**
         * How many cards `player`, holding `held`, discards of at most `most`: the number of
         * picks the script makes next. The Done that ends fewer than `most` is taken out of the
         * script, as is the pick of a whole hand's last card, which Forge does not ask for.
         */
        int discardPicks(Player player, int most, int held) {
            checkAsserts();
            mode = Mode.PLAY;
            stopped = false;
            int picks = 0;
            int last = -1;
            for (int i = next; i < steps.size() && picks < most; i++) {
                if (op(steps.get(i)).equals("assert")) {
                    continue;
                }
                if (!isAnswerFor(steps.get(i), player, "discard")) {
                    break;
                }
                if (steps.get(i).getAsJsonObject("pick").get("pick").getAsString().equals("Done")) {
                    steps.remove(i);
                    break;
                }
                picks++;
                last = i;
            }
            if (picks > 0 && picks == held) {
                steps.remove(last);
            }
            return picks;
        }

        /**
         * How many of the `most` additional votes that `player` may cast the script casts. Forge
         * asks for the number before the player's first vote, and Vellum asks after it whether to
         * cast or decline each, so an answer that declines one is taken out of the script.
         */
        int additionalVotes(Player player, int most) {
            int asked = 0;
            int cast = 0;
            for (int i = next; i < steps.size() && asked <= most; i++) {
                JsonObject step = steps.get(i);
                if (op(step).equals("assert")) {
                    continue;
                }
                if (!isAnswerFor(step, player, "vote") && !isAnswerFor(step, player, "choose")
                        && !isAnswerFor(step, player, "choose-player")) {
                    break;
                }
                JsonObject pick = step.getAsJsonObject("pick");
                boolean declines = pick.has("pick") && "Done".equals(pick.get("pick").getAsString());
                if (asked > 0 && declines) {
                    steps.remove(i--);
                } else if (asked > 0) {
                    cast++;
                }
                asked++;
            }
            return cast;
        }

        /**
         * Brings `player`'s answer for `purpose` ahead of the other player's answer for it, for
         * two choices that Vellum asks in turn order (CR 101.4) and Forge in another, such as a
         * clash, where Forge asks the player who clashed first.
         */
        void answerFirst(Player player, String purpose) {
            if (next + 1 < steps.size() && isAnswerFor(steps.get(next + 1), player, purpose)) {
                JsonObject other = steps.get(next);
                if (op(other).equals("answer") && other.get("player").getAsInt() != seat(player)
                        && other.has("purpose") && purpose.equals(other.get("purpose").getAsString())) {
                    Collections.swap(steps, next, next + 1);
                }
            }
        }

        /**
         * "Up to one card of each card type": Forge asks about the types in another order than
         * Vellum, so bring forward the pick among these `options`, or else a "Done".
         */
        void orderTypePick(Player player, CardCollectionView options) {
            int first = -1;
            int done = -1;
            int match = -1;
            for (int i = next; i < steps.size() && match < 0; i++) {
                JsonObject step = steps.get(i);
                if (op(step).equals("assert")) {
                    continue;
                }
                if (!isAnswerFor(step, player, "choose")) {
                    break;
                }
                first = first < 0 ? i : first;
                JsonObject pick = step.getAsJsonObject("pick");
                if (!pick.has("card")) {
                    done = done < 0 ? i : done;
                } else if (options.stream().anyMatch(card -> named(card, pick.get("card").getAsString()))) {
                    match = i;
                }
            }
            int chosen = match < 0 ? done : match;
            if (chosen > first) {
                Collections.swap(steps, first, chosen);
            }
        }

        /**
         * A single search for one of each kind can ask for the kinds in any order.
         * Match only picks from this search, leaving other answers in place.
         */
        boolean orderSearchPair(Player player, List<?> options) {
            int first = -1;
            int stopAt = -1;
            for (int i = next; i < steps.size(); i++) {
                JsonObject step = steps.get(i);
                if (op(step).equals("assert")) {
                    continue;
                }
                if (!isAnswerFor(step, player, "search-pair")) {
                    break;
                }
                if (first < 0) {
                    first = i;
                }
                JsonObject pick = step.getAsJsonObject("pick");
                if (!pick.has("card")) {
                    if (i == first) {
                        return true;
                    }
                    stopAt = i;
                    break;
                }
                String name = pick.get("card").getAsString();
                if (options.stream().anyMatch(option -> option instanceof Card card && named(card, name))) {
                    if (i != first) {
                        JsonObject firstPick = steps.get(first).getAsJsonObject("pick");
                        steps.get(i).add("pick", firstPick);
                        steps.get(first).add("pick", pick);
                    }
                    return true;
                }
            }
            if (stopAt >= 0) {
                // Vellum found the other kinds and stopped. Finding none of this kind
                // here is that stop, which Forge does not ask about again.
                steps.remove(stopAt);
            }
            return false;
        }

        /**
         * Which opponent chooses between two piles. Forge asks before the cards are separated and
         * Vellum after, so the answer is taken from behind the picks that separate them.
         */
        Player takePileChooser(Player player) {
            int i = next;
            while (i < steps.size() && (isAnswerFor(steps.get(i), player, "separate")
                    || isAnswerFor(steps.get(i), player, "separate-revealed"))) {
                i++;
            }
            if (i == steps.size() || !isAnswerFor(steps.get(i), player, "choose")
                    || !steps.get(i).getAsJsonObject("pick").has("player")) {
                return null;
            }
            int seat = steps.remove(i).getAsJsonObject("pick").get("player").getAsInt();
            return game.getRegisteredPlayers().get(seat);
        }

        /** Forge can settle a type with one legal permanent before asking for the other types. */
        void takeForcedSacrifice(Player player, Card permanent) {
            for (int i = next; i < steps.size() && isAnswerFor(steps.get(i), player, "sacrifice"); i++) {
                JsonObject pick = steps.get(i).getAsJsonObject("pick");
                if (pick.has("card") && named(permanent, pick.get("card").getAsString())) {
                    steps.remove(i);
                    return;
                }
            }
        }

        void finishTypeSelection() {
            if (typeSelection != null && !typeSelection.byType().isEmpty()) {
                throw new StepFailed("Forge did not offer the remaining choices " + typeSelection.byType());
            }
            typeSelection = null;
        }

        // ---- Priority ----

        /**
         * The setup puts the game in a step without Forge counting the main phases that have
         * begun, so "your second main phase" would name the one after a combat of the
         * starting turn's first main phase as the first.
         */
        private void countSetupMainPhases(PhaseType start) {
            int mains = start.isBefore(PhaseType.MAIN1) ? 0 : start.isBefore(PhaseType.MAIN2) ? 1 : 2;
            try {
                java.lang.reflect.Field begun = PhaseHandler.class.getDeclaredField("nMainsThisTurn");
                begun.setAccessible(true);
                begun.setInt(game.getPhaseHandler(), mains);
            } catch (ReflectiveOperationException e) {
                throw new StepFailed("cannot count the main phases of the setup: " + e);
            }
        }

        List<SpellAbility> priority(Player player) {
            finishTypeSelection();
            skipUnaskedMay();
            PhaseHandler phases = game.getPhaseHandler();
            boolean active = phases.getPlayerTurn() == player;
            if (System.getenv("VELLUM_FORGE_TRACE") != null) {
                notes.add("priority p" + seat(player) + " " + where() + " mode " + mode + " next " + next);
            }
            if (openingStack > 0) {
                // GameState can move a permanent to the graveyard before its dies trigger
                // is registered. A pass for that trigger would instead advance the phase.
                if (game.getStack().size() < openingStack) {
                    throw new Unsupported("an opening stack with triggers Forge did not put on the stack");
                }
                openingStack = 0;
            }
            if (next <= setupTarget && game.getStack().isEmpty()) {
                // Loading a GameState can move permanents to the graveyard before the
                // triggers they cause are registered, so the opening target never comes up.
                throw new Unsupported("a setup trigger whose target Forge did not ask for");
            }
            if (next <= setupTarget && steps.get(next).get("kind").getAsString().equals("TriggerOrder")) {
                // Forge orders triggers before any priority, so it saw fewer of them.
                throw new Unsupported("setup triggers whose order Forge did not ask for");
            }
            setupTarget = -1;
            if (mode == Mode.ADVANCE) {
                if (!reached() || !active && seat(player) != advanceDecider
                        || game.getStack().size() > advanceStackLimit) {
                    return null;
                }
                // A pass in an earlier step is not one that a later advance waits for: with an
                // additional combat phase, the turn comes to the same step again.
                if (phases.getTurn() != passTurn || phases.getPhase() != passPhase) {
                    passPhase = null;
                }
                mode = Mode.PLAY;
                stopped = true;
            }
            if (mode == Mode.RESOLVE) {
                if (onStack(resolving) || game.getStack().size() > resolveStackLimit || !active) {
                    return null;
                }
                mode = Mode.PLAY;
                stopped = true;
            }
            // Forge skips the priority of a combat damage step in which no damage is dealt.
            while (next < steps.size() && isPriorityPass(steps.get(next)) && steps.get(next).has("phase")
                    && phases.getPhase().isAfter(PhaseType.valueOf(steps.get(next).get("phase").getAsString()))) {
                next++;
            }
            // With no card in the library that matches, Forge resolves "you may search" unasked.
            if (stopped && isAnswerFor(peekPastAsserts(), player, "may-search")) {
                checkAsserts();
                next++;
            }
            // Where Vellum's runner stops, as its exact profile does: at a decision with more than
            // a pass in it, and at a breakpoint the next step sets: the active player's next
            // priority before a Resolve, the target of an AdvanceTo.
            JsonObject head = peekPastAsserts();
            if (head != null && op(head).equals("answer") && !head.get("kind").getAsString().equals("Priority")) {
                // Forge is at priority, so no handler is left to take this answer.
                String purpose = head.has("purpose") && !head.get("purpose").isJsonNull()
                        ? head.get("purpose").getAsString() : head.get("kind").getAsString();
                boolean untapStep = purpose.equals("keep-tapped")
                        || purpose.equals("untap") && game.getStack().isEmpty();
                if (untapStep && phases.getPhase() != PhaseType.UNTAP) {
                    // The untap step's question of what stays tapped, or of which land untaps
                    // under "Players can't untap more than one nonbasic land during their
                    // untap steps.", comes after the end of
                    // the turn before, where Vellum gives no priority that only passes: pass
                    // here until Forge asks it in the untap step.
                    return null;
                }
                if (purpose.equals("modes") && phases.getPhase() != PhaseType.MAIN1) {
                    // The modes of an ability that triggers as a later step begins, such as "at the
                    // beginning of your end step", where Vellum gives no priority that only passes
                    // in the steps between, the second main phase among them: pass here until Forge
                    // asks.
                    return null;
                }
                if (isAnswerFor(head, phases.getPlayerTurn(), "cleanup")) {
                    // Vellum gives no priority where neither player could act, so its next
                    // answer can be the CR 514.1 discard while Forge is still giving priority
                    // in an earlier step of that turn: pass here until Forge asks.
                    return null;
                }
                if (purpose.equals("discard") && (head.get("kind").getAsString().equals("YesNo")
                        || beforeScriptedPhase(head, phases))) {
                    // An ability that triggers later can draw and ask what to discard. Vellum
                    // only stops at that choice, so Forge passes the priorities on the way.
                    return null;
                }
                if (purpose.equals("cast-offer") || purpose.equals("cast-encoded-copy")) {
                    // The offer of a suspended card comes when its last time counter is removed
                    // in its owner's upkeep (CR 702.62a), which Vellum reaches without the
                    // priority that only passes in the steps before: pass here until Forge asks.
                    return null;
                }
                if (Set.of("one-of", "may", "move").contains(purpose) && beforeScriptedPhase(head, phases)) {
                    // An end step or later turn can trigger a resolving choice. Vellum skipped
                    // the priorities before that choice, which Forge still needs to pass.
                    return null;
                }
                if (!UNASKED_PURPOSES.contains(purpose) && (!game.getStack().isEmpty() || phases.inCombat())) {
                    // Vellum gives no priority where neither player could act, so it went on
                    // resolving the stack or through combat to a choice it then answered (a
                    // Siege defeated by burn or combat damage offers its back face): both
                    // pass here until Forge asks.
                    return null;
                }
                if (!UNASKED_PURPOSES.contains(purpose)) {
                    throw new StepFailed("Vellum answered a \"" + purpose + "\" choice for p" + head.get("player").getAsInt()
                            + " that Forge never asked for; the harness may not handle this purpose");
                }
            }
            if (head != null && head.has("empty_stack") && !game.getStack().isEmpty()) {
                // Vellum took this action once the stack was empty, having resolved a trigger
                // of the setup or of the action before (such as "When this land enters, you
                // gain 1 life") that nobody could answer. Forge gives priority on it: pass
                // until it resolves.
                return null;
            }
            if (head != null && Set.of("cast", "activate", "play_land").contains(op(head))
                    && beforeScriptedPhase(head, phases)) {
                // The next action is taken in a later step. Every priority that Vellum gave before
                // it is a pass in the script, so a choice that only Forge sees here, such as an
                // equip ability in the upkeep, is no reason to stop.
                if (stopped) {
                    checkAsserts();
                    stopped = false;
                }
                return null;
            }
            // Vellum asked this player here, perhaps for a choice that `hasChoice` misses:
            // Forge's `ComputerUtilCost.canPayCost` counts no mana from a filter land.
            boolean asked = head != null && head.has("decider") && head.get("decider").getAsInt() == seat(player);
            boolean mine = head != null && isPriorityStep(head, player);
            boolean stop;
            if (stopped || mine && (op(head).equals("answer") || paysForItself(head)
                    || holdsPriority(head)
                    || head.has("turn") && at(head)
                            && (!head.has("held") || holdsPriority(head)))) {
                stop = true;
            } else if (head != null && op(head).equals("resolve")) {
                stop = active || asked || hasChoice(player);
            } else if (head != null && op(head).equals("advance")) {
                stop = (active || asked) && at(head) || hasChoice(player);
            } else {
                stop = hasChoice(player);
            }
            if (!stop) {
                return null;
            }
            checkAsserts();
            JsonObject step = steps.get(next);
            switch (op(step)) {
                case "resolve" -> {
                    next++;
                    stopped = false;
                    PhaseHandler now = game.getPhaseHandler();
                    if (game.getStack().isEmpty() && passStack > 0 && passTurn == now.getTurn()
                            && passPhase == now.getPhase()) {
                        // Forge already resolved what this step resolves, with the pair of passes
                        // before it. Vellum gives priority in the regular combat damage step even
                        // where no creature deals damage (the second combat damage step of CR
                        // 510.4 after a first-strike step), and Forge skips that priority, so
                        // Forge's scripted passes run one step ahead of Vellum's and the pair that
                        // Vellum spent in the main phase is Forge's pair at the end step, on the
                        // stack. Stop here with the stack resolved, where the asserts apply.
                        mode = Mode.PLAY;
                        stopped = true;
                        return priority(player);
                    }
                    if (step.has("activation") && game.getStack().size() < step.get("stack").getAsInt()) {
                        // Forge put nothing on the stack for this activation.
                        return priority(player);
                    }
                    if (game.getStack().isEmpty()) {
                        throw new StepFailed("Resolve with an empty stack at step " + (next - 1));
                    }
                    resolving = resolvedLast(step);
                    SpellAbility effect = resolving.getSpellAbility();
                    if (effect instanceof WrappedAbility wrapped) {
                        effect = wrapped.getWrappedAbility();
                    }
                    // A targeted counter-removal trigger can omit the option to decline.
                    // Expose the recorded resolution choice even when the target has no counters.
                    if (effect.getApi() == ApiType.RemoveCounter
                            && isAnswerFor(peekPastAsserts(), effect.getActivatingPlayer(), "may")) {
                        effect.getMapParams().put("Optional", "True");
                    }
                    resolveStackLimit = step.has("remaining_stack")
                            ? step.get("remaining_stack").getAsInt() : Integer.MAX_VALUE;
                    shares.clear();
                    if (step.has("counters")) {
                        step.getAsJsonArray("counters").forEach(share -> shares.add(share.getAsJsonObject()));
                    }
                    moved.clear();
                    if (step.has("moved")) {
                        step.getAsJsonArray("moved").forEach(kind -> moved.add(kind.getAsJsonObject()));
                    }
                    mode = Mode.RESOLVE;
                    return null;
                }
                case "advance" -> {
                    next++;
                    stopped = false;
                    advanceTurn = step.get("turn").getAsInt();
                    advancePhase = PhaseType.valueOf(step.get("phase").getAsString());
                    advanceStackLimit = step.has("stack") ? step.get("stack").getAsInt() : Integer.MAX_VALUE;
                    if (!at(step) && passTurn == advanceTurn && passPhase == advancePhase
                            && game.getStack().size() <= advanceStackLimit) {
                        // Forge already gave the priority that this advance waits for, as the
                        // pass of the pair Vellum spent one step earlier. After a first-strike
                        // damage step Vellum gives priority in the regular damage step even
                        // where no creature deals damage (the second combat damage step of
                        // CR 510.4 always happens), and Forge skips that step's priority when no
                        // damage is dealt, so Vellum's last pair of passes is Forge's priority
                        // in the next step. Stop here, where the asserts apply.
                        mode = Mode.PLAY;
                        stopped = true;
                        return priority(player);
                    }
                    mode = Mode.ADVANCE;
                    PhaseHandler began = game.getPhaseHandler();
                    advanceAgain = began.getTurn() == advanceTurn && began.getPhase().isAfter(advancePhase);
                    advanceDecider = step.has("decider") ? step.get("decider").getAsInt() : -1;
                    return at(step) && (active || seat(player) == advanceDecider) ? priority(player) : null;
                }
                default -> {
                }
            }
            if (!mine) {
                if (hasChoice(player)) {
                    notes.add("unscripted: priority for p" + seat(player) + " at " + phases.getPhase()
                            + " before " + step + " (passed)");
                }
                return null;
            }
            next++;
            stopped = false;
            paymentDoubt = step.has("payment_doubt") ? step.get("payment_doubt").getAsString() : null;
            return switch (op(step)) {
                case "answer" -> {
                    // A priority pass: note where Forge gave it (see the "advance" step).
                    passTurn = game.getPhaseHandler().getTurn();
                    passPhase = game.getPhaseHandler().getPhase();
                    passStack = game.getStack().size();
                    yield null;
                }
                case "play_land" -> List.of(landPlay(player, step));
                case "cast" -> {
                    taps = step.getAsJsonArray("taps");
                    keepMana = step.getAsJsonArray("keep_mana");
                    SpellAbility spell;
                    try {
                        spell = cast(player, step);
                    } catch (StepFailed e) {
                        // "Cast this spell only during combat": Vellum went on to the step the
                        // script names without a pass of its own, so pass until Forge is there.
                        if (!game.getStack().isEmpty() || !beforeScriptedPhase(step, phases)) {
                            throw e;
                        }
                        next--;
                        yield null;
                    }
                    yield List.of(withCostPayments(spell, step));
                }
                case "activate" -> {
                    if (step.has("mana") && step.get("mana").getAsBoolean()) {
                        taps = step.has("priced_mana") ? step.getAsJsonArray("taps") : null;
                        // Forge gives the player priority again after putting any triggers
                        // from the activation onto the stack (CR 117.5).
                        stopped = true;
                        SpellAbility mana = withAnnouncedX(player, manaAbility(player, step));
                        // The card keeps its ability for later uses, so a copy gets the scripted
                        // cost ("Sacrifice an artifact: Add {C}{C}").
                        yield List.of(step.has("sacrifice-cost") || step.has("tap-chosen")
                                ? withCostPayments(mana.copy(player), step) : mana);
                    }
                    taps = step.getAsJsonArray("taps");
                    keepMana = step.getAsJsonArray("keep_mana");
                    yield List.of(withCostPayments(activate(player, step), step));
                }
                default -> throw new StepFailed("unknown step " + step);
            };
        }

        /**
         * A copy of the mana ability with the X the player announces for its cost, as "Remove any
         * number of storage counters" has it. The card keeps its ability for later uses.
         */
        SpellAbility withAnnouncedX(Player player, SpellAbility mana) {
            if (mana.getPayCosts() == null || !mana.getPayCosts().hasXInAnyCostPart()) {
                return mana;
            }
            JsonObject x = takeFollowing(player, Set.of("X"));
            if (x == null) {
                return mana;
            }
            SpellAbility announced = mana.copy(player);
            announced.setXManaCostPaid(x.get("n").getAsInt());
            return announced;
        }

        /**
         * Whether the step activates an ability whose cost the source pays by tapping itself for
         * mana, such as Mutavault's {1} paid with Mutavault. CR 605.3a: "a player may activate
         * an activated mana ability whenever they have priority" and CR 602.2b allows paying
         * with any mana the player can produce, which includes the source's own. Forge's
         * `ComputerUtilCost.canPayCost` does not count the source's own mana, so `hasChoice` is
         * false where Vellum offered the activation, and the harness would pass.
         */
        boolean paysForItself(JsonObject step) {
            if (!op(step).equals("activate") || !step.has("taps") || !step.has("card")) {
                return false;
            }
            String name = step.get("card").getAsString();
            for (var tap : step.getAsJsonArray("taps")) {
                if (tap.isJsonPrimitive() && tap.getAsString().equals(name)) {
                    return true;
                }
            }
            return false;
        }

        /**
         * Whether Vellum's player took the step while something waited on the stack, and Forge's
         * stack is down to what Vellum's held. CR 117.4: "If all players pass in succession ...
         * the spell or ability on top of the stack resolves", which a script writes as a `resolve`
         * step, so here the player acted without passing. Vellum also resolves an object with no
         * step when both players could only pass. Forge still has that object, so its stack is
         * larger than `held` and both players pass here until it resolves. When that object put
         * a trigger on Vellum's stack the sizes match, but Forge has the spell on top where
         * `held_ability` says Vellum had an ability.
         * `hasChoice` cannot decide it: Forge's `ComputerUtilCost.canPayCost` can refuse a cost
         * the player can pay, as {1} with only a Mystic Gate untapped.
         */
        boolean holdsPriority(JsonObject step) {
            return step.has("held") && !game.getStack().isEmpty()
                    && game.getStack().size() <= step.get("held").getAsInt()
                    && !(step.has("held_ability") && game.getStack().peekAbility().isSpell());
        }

        boolean isPriorityStep(JsonObject step, Player player) {
            String op = op(step);
            if (op.equals("answer")) {
                return step.get("kind").getAsString().equals("Priority") && step.get("player").getAsInt() == seat(player);
            }
            return (op.equals("cast") || op.equals("activate") || op.equals("play_land"))
                    && step.get("player").getAsInt() == seat(player);
        }

        boolean at(JsonObject advance) {
            PhaseHandler phases = game.getPhaseHandler();
            return phases.getTurn() == advance.get("turn").getAsInt()
                    && phases.getPhase() == PhaseType.valueOf(advance.get("phase").getAsString());
        }

        boolean beforeScriptedPhase(JsonObject step, PhaseHandler phases) {
            return step.has("turn") && (phases.getTurn() < step.get("turn").getAsInt()
                    || phases.getTurn() == step.get("turn").getAsInt()
                    && phases.getPhase().isBefore(PhaseType.valueOf(step.get("phase").getAsString())));
        }

        boolean reached() {
            PhaseHandler phases = game.getPhaseHandler();
            int turn = phases.getTurn();
            if (advanceAgain && turn == advanceTurn) {
                if (phases.getPhase().isAfter(advancePhase)) {
                    return false;
                }
                advanceAgain = false;
            }
            // With only creatures of power 0 attacking, Forge skips the damage step and gives its
            // next priority at the end of combat, where nothing has happened in between.
            if (advancePhase == PhaseType.COMBAT_DAMAGE && turn == advanceTurn
                    && phases.getPhase() == PhaseType.COMBAT_END && game.getStack().isEmpty()) {
                return true;
            }
            if (turn > advanceTurn || (turn == advanceTurn && phases.getPhase().isAfter(advancePhase))) {
                throw new StepFailed("passed turn " + advanceTurn + " " + advancePhase + " without priority there");
            }
            return turn == advanceTurn && phases.getPhase() == advancePhase;
        }

        /**
         * The deepest stack entry a "resolve" step resolves: the top one, or where the step
         * says how many objects Vellum's stack held as the Resolve began ("stack", n) and
         * Forge's holds more, the n-th from the bottom. Vellum gives no priority to a player
         * who could only pass, so a counterspell cast at a player with no answer resolved in
         * Vellum as it was cast, and Forge's harness resolves it first.
         */
        SpellAbilityStackInstance resolvedLast(JsonObject step) {
            int above = step.has("stack") ? game.getStack().size() - step.get("stack").getAsInt() : 0;
            SpellAbilityStackInstance last = game.getStack().peek();
            for (SpellAbilityStackInstance si : game.getStack()) {
                if (above-- < 0) {
                    break;
                }
                last = si;
            }
            return last;
        }

        boolean onStack(SpellAbilityStackInstance entry) {
            for (SpellAbilityStackInstance si : game.getStack()) {
                if (si == entry) {
                    return true;
                }
            }
            return false;
        }

        /** Whether `player` could do anything but pass: play a land, cast a spell, activate a non-mana ability. */
        boolean hasChoice(Player player) {
            for (Card card : game.getCardsInGame()) {
                // Only the top card of the player's own library may be playable from there.
                if (card.isInZone(ZoneType.Stack) || card.isInZone(ZoneType.Library)
                        && !player.getTopXCardsFromLibrary(1).contains(card)) {
                    continue;
                }
                for (SpellAbility sa : card.getAllPossibleAbilities(player, true)) {
                    if (sa.isManaAbility()) {
                        // Vellum offers a mana ability that is activated only as an instant
                        // (CR 605.3b) as a choice, like any other activation.
                        if (sa.getRestrictions().isInstantSpeed() && sa.canPlay()
                                && ComputerUtilCost.canPayCost(sa, player, false)) {
                            return true;
                        }
                        continue;
                    }
                    if (sa.isLandAbility()) {
                        if (player.canPlayLand(card, false, sa)) {
                            return true;
                        }
                        continue;
                    }
                    if (sa.canPlay() && ComputerUtilCost.canPayCost(sa, player, false) && hasTargets(sa)) {
                        if (System.getenv("VELLUM_FORGE_TRACE") != null) {
                            notes.add("choice for p" + seat(player) + ": " + sa);
                        }
                        return true;
                    }
                }
            }
            return false;
        }

        /**
         * The spell that casting `card` with `sa` would put on the stack, for Forge's casting and
         * targeting restrictions to read. Forge sets the origin only when it moves a cast to the stack.
         */
        Card proposed(SpellAbility sa, Card card) {
            Card copy = CardCopyService.getLKICopy(card);
            Card other = sa.getAlternateHost(copy);
            Card spell = other == null ? copy : other;
            // The copy keeps the mana value of the card as it was before it was turned face down.
            spell.setLKICMC(-1);
            spell.setCastFrom(card.getZone());
            return spell;
        }

        boolean hasTargets(SpellAbility sa) {
            if (sa.getApi() == ApiType.Charm) {
                // A modal spell's targets are on its modes, and it can be cast while enough of
                // them have legal ones (CR 601.2b, 601.2c).
                int num = AbilityUtils.calculateAmount(sa.getHostCard(), sa.getParamOrDefault("CharmNum", "1"), sa);
                int min = sa.hasParam("MinCharmNum")
                        ? AbilityUtils.calculateAmount(sa.getHostCard(), sa.getParam("MinCharmNum"), sa) : num;
                long open = CharmEffect.makePossibleOptions(sa).stream().filter(mode -> {
                    mode.setActivatingPlayer(sa.getActivatingPlayer());
                    return hasTargets(mode);
                }).count();
                if (open < min) {
                    return false;
                }
            }
            for (SpellAbility part = sa; part != null; part = part.getSubAbility()) {
                if (part.usesTargeting()) {
                    TargetRestrictions tr = part.getTargetRestrictions();
                    if (tr.getMinTargets(part.getHostCard(), part) > 0 && candidates(part).isEmpty()) {
                        return false;
                    }
                }
            }
            return true;
        }

        List<GameObject> candidates(SpellAbility sa) {
            SpellAbility spell = sa.getRootAbility();
            Card host = spell.getHostCard();
            CardStateName face = spell.getCardStateName();
            if (spell.isSpell() && !host.isInZone(ZoneType.Stack) && face != null
                    && face != host.getCurrentStateName()) {
                // Protection checks the targeting spell's host card. While the script is choosing
                // targets, Forge still has the card in its original zone and on its original face.
                sa = sa.copy(proposed(spell, host), true);
            }
            List<GameObject> result = new ArrayList<>();
            for (GameEntity entity : sa.getTargetRestrictions().getAllCandidates(sa, false)) {
                // A spell is targeted as itself, not as its card on the stack.
                if (!(entity instanceof Card card && card.isInZone(ZoneType.Stack))) {
                    result.add(entity);
                }
            }
            for (SpellAbilityStackInstance si : game.getStack()) {
                if (sa.canTargetSpellAbility(si.getSpellAbility())) {
                    result.add(si.getSpellAbility());
                }
            }
            return result;
        }

        // ---- Actions ----

        Card find(Player player, String name, ZoneType... zones) {
            return find(player, name, false, zones);
        }

        Card find(Player player, String name, boolean mayUsePermission, ZoneType... zones) {
            for (ZoneType zone : zones) {
                for (Card card : game.getCardsIn(zone)) {
                    if (!named(card, name)) {
                        continue;
                    }
                    Player holder = zone == ZoneType.Battlefield ? card.getController() : card.getOwner();
                    // A permission can let this player play another player's card from exile or from
                    // a graveyard, as Havengul Lich's does.
                    if (holder == player || mayUsePermission
                            && (zone == ZoneType.Exile || zone == ZoneType.Graveyard)
                            && card.getAllPossibleAbilities(player, true).stream()
                                    .anyMatch(sa -> (sa.isSpell() || sa.isLandAbility()) && sa.canPlay())) {
                        return card;
                    }
                }
            }
            throw new StepFailed("p" + seat(player) + " has no " + name);
        }

        /**
         * Whether `sa` plays its card under the permission of the permanent that `permission` picks,
         * the answer to Vellum's question which of several it uses ("play-permission"), or under any
         * where Vellum asked nothing. Forge has one ability for each permission.
         */
        static boolean usesPermission(SpellAbility sa, JsonObject permission) {
            if (permission == null) {
                return true;
            }
            if (!permission.has("card")) {
                throw new StepFailed("the harness can't name a permission that no permanent gives");
            }
            return sa.getMayPlayOption() != null
                    && named(sa.getMayPlayOption().getHost(), permission.get("card").getAsString());
        }

        SpellAbility landPlay(Player player, JsonObject step) {
            JsonObject permission = takeFollowingFor(player, "play-permission");
            // A permission can allow a land play from exile, including from another player's exile.
            // A static rule change can also allow a land play from any player's graveyard or the top of a
            // library. Check every matching card across zones so an unplayable copy in an earlier
            // zone (such as an Island surveiled into the graveyard while Glarb plays one from the
            // library) does not hide a playable one.
            String name = step.get("card").getAsString();
            Card found = null;
            for (ZoneType zone : new ZoneType[] {
                    ZoneType.Hand, ZoneType.Exile, ZoneType.Graveyard, ZoneType.Library}) {
                for (Card card : game.getCardsIn(zone)) {
                    boolean twoLands = hasTwoLandFaces(card);
                    if (!named(card, name)
                            && !(twoLands && card.getState(CardStateName.Backside).getName().equals(name))) {
                        continue;
                    }
                    Player holder = zone == ZoneType.Battlefield ? card.getController() : card.getOwner();
                    if (holder != player && zone != ZoneType.Exile && zone != ZoneType.Graveyard) {
                        continue;
                    }
                    if (found == null && holder == player) {
                        found = card;
                    }
                    for (SpellAbility sa : card.getAllPossibleAbilities(player, true)) {
                        // A card with two land faces is played as the face the step names.
                        if (twoLands && !sa.getCardState().getName().equals(name)) {
                            continue;
                        }
                        if (sa.isLandAbility() && sa.canPlay() && usesPermission(sa, permission)) {
                            sa.setActivatingPlayer(player);
                            return sa;
                        }
                    }
                }
            }
            if (found == null) {
                throw new StepFailed("p" + seat(player) + " has no " + name);
            }
            throw new StepFailed("Forge offers no land play for " + found);
        }

        /** Whether both faces of a modal double-faced card are lands, as a Pathway's are (CR 712.9). */
        static boolean hasTwoLandFaces(Card card) {
            return card.isModal() && card.hasState(CardStateName.Backside)
                    && card.getState(CardStateName.Original).getType().isLand()
                    && card.getState(CardStateName.Backside).getType().isLand();
        }

        /** Forge puts each spell on its own card state, with separate abilities for these casting modes. */
        static String spellMode(SpellAbility ability) {
            if (ability.isCastFaceDown()) {
                return "Morph";
            }
            if (ability.isKeyword(Keyword.FUSE)) {
                return "Fuse";
            }
            return ability.hasParam("Prototype") ? "Prototype" : null;
        }

        /** The name Forge gives the alternative cost of Vellum's casting option `cost`. */
        static String alternativeName(String cost) {
            return switch (cost) {
                case "Foretell" -> "Foretold";
                case "MoreThanMeetsTheEye" -> "MTMtE";
                default -> cost;
            };
        }

        static boolean matchesSpell(SpellAbility ability, JsonObject step) {
            if (!ability.isSpell()) {
                return false;
            }
            CardStateName state = ability.getCardStateName();
            if (step.has("spell")) {
                return state != null && ability.getCardState().getName().equals(step.get("spell").getAsString());
            }
            return state == null || state == CardStateName.Original;
        }

        /**
         * The card to cast for one found by its name: of the cards of that name in the same graveyard,
         * the first that Forge offers a spell of. A permission may be for the top card alone, as
         * Bösium Strip's is.
         */
        private static Card castable(Player player, Card found) {
            if (!found.isInZone(ZoneType.Graveyard) || !found.getAllPossibleAbilities(player, true).isEmpty()) {
                return found;
            }
            for (Card card : found.getOwner().getCardsIn(ZoneType.Graveyard)) {
                if (card.getName().equals(found.getName()) && !card.getAllPossibleAbilities(player, true).isEmpty()) {
                    return card;
                }
            }
            return found;
        }

        SpellAbility cast(Player player, JsonObject step) {
            String name = step.get("card").getAsString();
            String cost = step.has("cost") ? step.get("cost").getAsString() : null;
            boolean escape = "Escape".equals(cost);
            // Escape, retrace and disturb each cast the card from its owner's graveyard.
            boolean graveyardCost = escape || "Retrace".equals(cost) || "Disturb".equals(cost);
            Card card = castable(player, graveyardCost || step.has("from_graveyard")
                    ? find(player, name, true, ZoneType.Graveyard)
                    : find(player, name, true, ZoneType.Hand, ZoneType.Graveyard, ZoneType.Exile, ZoneType.Library,
                            ZoneType.Command));
            boolean withoutManaCost = "WithoutManaCost".equals(cost);
            SpellAbility chosen = null;
            SpellAbility plain = null;
            // The cast of a card that an effect lets its owner cast without paying its mana cost,
            // as from the top of their library, where Vellum's step names no cost.
            SpellAbility permittedFree = null;
            // A permission for a spell of each permanent type is one permission for each type in
            // Forge, which its text names, where Vellum asks for the type once the cast begins
            // (its purpose "card-type").
            JsonObject chosenPermission = card.isInZone(ZoneType.Graveyard) || card.isInZone(ZoneType.Library)
                    ? takeFollowingFor(player, "play-permission") : null;
            JsonObject type = card.isInZone(ZoneType.Graveyard) ? takeFollowingFor(player, "card-type") : null;
            for (SpellAbility sa : card.getAllPossibleAbilities(player, true)) {
                String mode = spellMode(sa);
                String asType = sa.getMayPlayOption() == null ? null
                        : sa.getMayPlayOption().getAbility().getParam("MayPlayText");
                if (type != null && !type.get("name").getAsString().equals(asType)
                        || !usesPermission(sa, chosenPermission)) {
                    continue;
                }
                if (!matchesSpell(sa, step) || card.getOwner() != player && !sa.canPlay()) {
                    continue;
                }
                if (mode != null) {
                    if (mode.equals(cost)) {
                        chosen = sa;
                        break;
                    }
                    continue;
                }
                if (withoutManaCost) {
                    CardPlayOption permission = sa.getMayPlayOption();
                    // A permission to cast it from the top of the library for life, as Gwenom's,
                    // from exile for life, as Valgavoth's, or from a graveyard for life, as Eye
                    // of Duskmantle's, names the life as the cost paid instead of the mana cost.
                    boolean forLife = permission != null && permission.getAltManaCost() != null
                            && (card.isInZone(ZoneType.Library) || card.isInZone(ZoneType.Exile)
                                    || card.isInZone(ZoneType.Graveyard));
                    if (permission != null && (forLife || permission.getPayManaCost() == CardPlayOption.PayManaCost.NO)
                            && sa.getAlternativeCost() == null && sa.canPlay()) {
                        chosen = sa;
                        break;
                    }
                    continue;
                }
                // An alternative cost no keyword names, as Force of Will's, is a spell Forge
                // builds from a static ability: one that is not the card's basic spell and has
                // no keyword's alternative cost.
                // A permission to cast an exiled card for another cost, as airbend gives, is such a
                // spell too, but Vellum's step names no cost for it: it is the card's plain cast.
                CardPlayOption permitted = sa.getMayPlayOption();
                boolean forAnotherCost = card.isInZone(ZoneType.Exile) && sa.getAlternativeCost() == null
                        && permitted != null && permitted.getAltManaCost() != null;
                if (forAnotherCost && step.has("given_mana")) {
                    // A cost another permanent gives a card in exile, as Warped Space's {0}: each
                    // such permanent has a spell of its own here, beside the plain cast.
                    if (costsMana(sa, step.get("given_mana").getAsString()) && sa.canPlay()) {
                        chosen = sa;
                        break;
                    }
                    continue;
                }
                boolean unnamed = sa.getAlternativeCost() == null && !sa.isBasicSpell() && !forAnotherCost;
                if (unnamed && permitted != null && permitted.getPayManaCost() == CardPlayOption.PayManaCost.NO
                        && sa.canPlay()) {
                    permittedFree = sa;
                }
                boolean alternative = sa.getAlternativeCost() != null || unnamed;
                // A plotted card is cast from exile without paying its mana cost: Forge's own
                // alternative cost for it, taken whenever the step names no cost.
                if (cost == null && sa.getAlternativeCost() != null && sa.getAlternativeCost().name().equals("Plotted")) {
                    chosen = sa;
                    break;
                }
                // Vellum uses the card's own permission to cast it from exile before another
                // effect's that offers nothing more, as Elite Spellbinder's, which costs {2} more.
                boolean itsOwn = card.isInZone(ZoneType.Exile) && permitted != null
                        && permitted.getHost().equals(card) && (plain == null || plain.getMayPlayOption() == null
                        || plain.getMayPlayOption().getAltManaCost() == null);
                if (!alternative && (plain == null || itsOwn)) {
                    plain = sa;
                }
                // Forge has such a spell for the Adventure of a card of the player's own too, where
                // an effect lets them cast it from exile.
                boolean adventure = card.isInZone(ZoneType.Exile) && step.has("spell") && permitted != null;
                if (cost == null && (card.getOwner() != player || adventure) && alternative
                        && sa.getPayCosts().getTotalMana().isZero()) {
                    chosen = sa; // The permission to cast the card without its mana cost.
                    break;
                }
                boolean conditional = "ConditionalAlternative".equals(cost);
                if (step.has("given_mana") && !costsMana(sa, step.get("given_mana").getAsString())) {
                    continue; // The same keyword as the card prints it, for another cost.
                }
                if (alternative && cost != null && (conditional
                        ? sa.canPlay()
                        // Forge has no alternative cost named for cleave: its cleave cast is
                        // another spell of the card, unnamed as Force of Will's.
                        : unnamed ? cost.equalsIgnoreCase("Alternative") || cost.equals("Cleave")
                        : sa.getAlternativeCost().name().equalsIgnoreCase(alternativeName(cost)))) {
                    chosen = sa;
                }
            }
            // Awaken adds a target. Falling back to the plain spell would silently drop it.
            if (chosen == null && "Awaken".equals(cost)) {
                throw new StepFailed("Forge offers no awaken cost for " + name);
            }
            if (chosen == null && !escape && !withoutManaCost && !"ConditionalAlternative".equals(cost) && !"Morph".equals(cost) && !"Fuse".equals(cost) && !"Prototype".equals(cost)) {
                chosen = plain; // with an optional cost, chosen on the spell itself below
            }
            if (chosen == null && cost == null) {
                chosen = permittedFree;
            }
            if (chosen == null) {
                throw new StepFailed("Forge offers no castable spell for " + name + (cost == null ? "" : " with " + cost));
            }
            if (cost != null && !withoutManaCost && !"ConditionalAlternative".equals(cost) && spellMode(chosen) == null && chosen.getAlternativeCost() == null) {
                List<OptionalCostValue> picked = optionalCosts(chosen, cost);
                if (picked.isEmpty()) {
                    keywordCost = cost; // a keyword cost, chosen as Forge casts
                } else {
                    chosen = forge.game.GameActionUtil.addOptionalCosts(chosen, picked);
                }
            }
            chosen = withAdditionalCostChoice(chosen, step);
            chosen.setActivatingPlayer(player);
            splicing = new ArrayList<>();
            splicedCast = step.has("splice");
            if (step.has("splice")) {
                step.getAsJsonArray("splice").forEach(spliced -> splicing.add(spliced.getAsString()));
            }
            Integer divided = step.has("divided") ? step.get("divided").getAsInt() : null;
            if (chosen.isOptionalCostPaid(OptionalCost.PromiseGift)) {
                // The targets' "if the gift was promised" asks the card's casting spell,
                // which Forge names only later.
                chosen.getHostCard().setCastSA(chosen);
                // Vellum chooses the recipient before the targets, so take its answer first.
                JsonObject recipient = takeFollowingFor(player, "choose-player");
                if (recipient != null) {
                    scriptPromise(chosen, recipient);
                }
            }
            // "You may exile any number of creature cards from your graveyard" exiles X of them, which
            // `withCostPayments` reads from the number of picks.
            boolean exilesX = !escape && chosen.getPayCosts().getCostParts().stream()
                    .anyMatch(part -> part instanceof CostExile exile && "X".equals(exile.getAmount())
                            && exile.getFrom().equals(List.of(ZoneType.Graveyard)));
            if (step.has("exile-cost") && !exilesX) {
                ZoneType from = escape ? ZoneType.Graveyard : ZoneType.Hand;
                ArrayDeque<JsonObject> picks = costPicks(step, "exile-cost");
                Cost payment = chosen.getPayCosts().copy();
                if (picks.size() == 1 && payment.getCostParts().stream().anyMatch(part ->
                        part instanceof CostExile exile && exile.getFrom().equals(List.of(ZoneType.Hand))
                                && exile.getType().contains("+cmcEQX"))) {
                    // CR 601.2b: a cost that exiles a card of mana value X gets X from the
                    // scripted card, before Forge validates any targets that require that X.
                    Card exiled = (Card) resolvePick(picks.peek(), List.copyOf(player.getCardsIn(ZoneType.Hand)));
                    chosen.setXManaCostPaid(exiled.getCMC());
                }
                payment.getCostParts().replaceAll(part -> part instanceof CostExile exile
                        && exile.getFrom().equals(List.of(from)) && exile.zoneRestriction == 1
                        ? new ScriptedExile(exile, picks) : part);
                chosen.setPayCosts(payment);
                exilePayment = new ExilePayment(escape ? new JsonArray() : null, picks);
            }
            if (step.has("escape-permanent")) {
                // "Exile a land you control" of an escape cost: the AI would choose the land.
                ArrayDeque<JsonObject> picks = costPicks(step, "escape-permanent");
                Cost payment = chosen.getPayCosts().copy();
                payment.getCostParts().replaceAll(part -> part instanceof CostExile exile
                        && exile.getFrom().equals(List.of(ZoneType.Battlefield)) && !exile.payCostFromSource()
                        ? new ScriptedExile(exile, picks) : part);
                chosen.setPayCosts(payment);
            }
            if (chosen.getPayCosts() != null && chosen.getPayCosts().getCostParts().stream()
                    .anyMatch(part -> part instanceof CostSacrifice sac && "All".equals(sac.getAmount()))) {
                Cost payment = chosen.getPayCosts().copy();
                payment.getCostParts().replaceAll(part -> part instanceof CostSacrifice sac && "All".equals(sac.getAmount())
                        ? new SacrificeAll(sac) : part);
                chosen.setPayCosts(payment);
            }
            prepare(player, chosen, divided);
            if (step.has("delve")) {
                exilePayment = new ExilePayment(step.getAsJsonArray("delve"),
                        exilePayment == null ? new ArrayDeque<>() : exilePayment.exile());
            }
            conspirePayment = step.has("tap-cost") ? costPicks(step, "tap-cost") : null;
            return chosen;
        }

        /** Whether the spell costs as much mana, of the same colors, as `mana`, such as "{W}{U}". */
        static boolean costsMana(SpellAbility spell, String mana) {
            ManaCost wanted = new ManaCost(mana.replace("}{", " ").replace("{", "").replace("}", ""));
            ManaCost paid = spell.getPayCosts().getTotalMana();
            return paid.getCMC() == wanted.getCMC() && paid.getColorProfile() == wanted.getColorProfile();
        }

        static List<OptionalCostValue> optionalCosts(SpellAbility spell, String cost) {
            List<OptionalCostValue> available = forge.game.GameActionUtil.getOptionalCostValues(spell);
            List<OptionalCostValue> picked = new ArrayList<>();
            for (String raw : cost.split(",")) {
                String token = raw.trim();
                if (token.isEmpty()) {
                    continue;
                }
                boolean matched = false;
                for (OptionalCostValue value : available) {
                    if (value.getType().name().equalsIgnoreCase(token) || value.toString().contains(token)) {
                        if (!picked.contains(value)) {
                            picked.add(value);
                        }
                        matched = true;
                    }
                }
                if (matched) {
                    continue;
                }
                int split = token.length();
                while (split > 0 && Character.isDigit(token.charAt(split - 1))) {
                    split--;
                }
                if (split < token.length()) {
                    String base = token.substring(0, split);
                    int wantedIndex = Integer.parseInt(token.substring(split));
                    int seen = 0;
                    for (OptionalCostValue value : available) {
                        if (value.getType().name().equalsIgnoreCase(base)) {
                            seen++;
                            if (seen == wantedIndex && !picked.contains(value)) {
                                picked.add(value);
                            }
                        }
                    }
                }
            }
            return picked;
        }

        /**
         * Forge's AI chooses all cost cards before paying mana. Replay the scripted picks
         * when this cost is paid, after any cards used for delve have been exiled.
         */
        private final class ScriptedExile extends CostExile {
            private final ArrayDeque<JsonObject> picks;

            /** The cost may take cards of several zones, as craft's materials (CR 702.167a). */
            ScriptedExile(CostExile cost, ArrayDeque<JsonObject> picks) {
                super(cost.getAmount(), cost.getType(), cost.getTypeDescription(), new ArrayList<>(cost.getFrom()));
                this.picks = picks;
            }

            /** The AI declines to exile a creature it would rather keep, and {@link #payAsDecided} picks. */
            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                if ((ICostVisitor<?>) visitor instanceof AiCostDecision) {
                    return (T) PaymentDecision.number(0);
                }
                return super.accept(visitor);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                // "One or more other artifacts you control with total mana value X": the total is no
                // property of a card, and the picks say how many there are.
                // "Two that share a card type": what they share is no property of one card either,
                // and Vellum offered only picks that share one.
                String costType = getType().replace("+withSharedCardType", "");
                String type = costType.split("\\+withTotalCMCEQ")[0];
                CardCollection candidates = CardLists.getValidCards(payer.getCardsIn(getFrom()),
                        type.split(";"), payer, ability.getHostCard(), ability);
                candidates = CardLists.filter(candidates, CardPredicates.canExiledBy(ability, effect));
                if (!type.equals(costType)) {
                    CardCollection exiled = new CardCollection();
                    while (!picks.isEmpty()) {
                        Card card = (Card) resolvePick(picks.poll(), List.copyOf(candidates));
                        candidates.remove(card);
                        exiled.add(card);
                    }
                    if (exiled.isEmpty() || CardLists.getTotalCMC(exiled) != ability.getXManaCostPaid()) {
                        throw new StepFailed(exiled + " do not pay " + this + " for X = " + ability.getXManaCostPaid());
                    }
                    return super.payAsDecided(payer, PaymentDecision.card(exiled), ability, effect);
                }
                return super.payAsDecided(payer, scriptedCostCards(this, ability, candidates, picks), ability, effect);
            }
        }

        /**
         * "Exile a spell you control": Forge's AI exiles every spell the cost accepts. Exile the
         * one the script picks, or the only one where Vellum asked nothing.
         */
        private final class ScriptedExileFromStack extends CostExileFromStack {
            private final ArrayDeque<JsonObject> picks;
            private SpellAbility exiled;

            ScriptedExileFromStack(CostExileFromStack cost, ArrayDeque<JsonObject> picks) {
                super(cost.getAmount(), cost.getType(), cost.getTypeDescription());
                this.picks = picks;
            }

            /** Forge may ask more than once, so the pick is kept. */
            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                T decided = super.accept(visitor);
                if (!(decided instanceof PaymentDecision every) || !((ICostVisitor<?>) visitor instanceof AiCostDecision)) {
                    return decided;
                }
                if (exiled == null) {
                    if (picks.isEmpty()) {
                        return decided;
                    }
                    exiled = (SpellAbility) resolvePick(picks.poll(), List.copyOf(every.sp));
                }
                return (T) PaymentDecision.spellabilities(List.of(exiled));
            }
        }

        /**
         * A spell whose additional cost is one of several ("blight 2 or pay {1}") is a spell for
         * each alternative in Forge (`GameActionUtil.getAdditionalCostSpell`), and its basic spell
         * pays none of them. Take the one Vellum paid: the alternative at the index of its
         * "cost-choice" answer where it asked, and otherwise the only one it could pay, the first
         * Forge can pay: the blight where a creature can be blighted. The blight's creature is
         * the script's where Vellum asked ("blight-cost").
         */
        SpellAbility withAdditionalCostChoice(SpellAbility spell, JsonObject step) {
            List<SpellAbility> alternatives = forge.game.GameActionUtil.getAdditionalCostSpell(spell);
            boolean only = alternatives.size() == 1 && alternatives.get(0) == spell;
            if (only && !step.has("blight-cost")) {
                return spell;
            }
            ArrayDeque<JsonObject> blight = step.has("blight-cost") ? costPicks(step, "blight-cost") : null;
            SpellAbility chosen;
            if (only) {
                // The blight is the spell's one such cost, as "you may blight 2" is.
                chosen = spell.copy();
            } else if (step.has("cost-choice")) {
                int index = step.get("cost-choice").getAsInt();
                if (index >= alternatives.size()) {
                    throw new StepFailed("alternative " + index + " of " + alternatives);
                }
                chosen = alternatives.get(index);
            } else {
                // Forge lists the alternatives it can pay, in the card's order, as Vellum does.
                // It doesn't count mana, so an activation that tapped nothing, as
                // "Reconfigure\u2014Pay {2} or {E}{E}{E}" paid with energy, takes the one of no mana.
                boolean untapped = spell.isActivatedAbility()
                        && (!step.has("taps") || step.getAsJsonArray("taps").isEmpty());
                chosen = !untapped ? alternatives.get(0) : alternatives.stream()
                        .filter(a -> a.getPayCosts().getTotalMana().isZero())
                        .findFirst().orElse(alternatives.get(0));
            }
            if (blight != null) {
                Cost payment = chosen.getPayCosts().copy();
                payment.getCostParts().replaceAll(part -> part instanceof CostBlight cost
                        ? new ScriptedBlight(cost, blight) : part);
                // "As an additional cost to cast this spell, blight X": a static ability of the card
                // adds the blight as the cost is paid. Pay it as the spell's own cost instead
                // (`withoutPrintedCost`).
                for (var raised : chosen.getHostCard().getStaticAbilities()) {
                    if (!raised.checkMode(forge.game.staticability.StaticAbilityMode.RaiseCost)
                            || !raised.getParamOrDefault("Cost", "").startsWith("Blight<")) {
                        continue;
                    }
                    for (CostPart part : new Cost(raised.getParam("Cost"), false).getCostParts()) {
                        if (part instanceof CostBlight cost) {
                            payment.getCostParts().add(new ScriptedBlight(cost, blight));
                        }
                    }
                }
                chosen.setPayCosts(payment);
            }
            return chosen;
        }

        /** The AI chooses the creature to blight internally. Use the script's choice. */
        private final class ScriptedBlight extends CostBlight {
            private final ArrayDeque<JsonObject> picks;

            ScriptedBlight(CostBlight cost, ArrayDeque<JsonObject> picks) {
                super(cost.getAmount());
                this.picks = picks;
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                JsonObject pick = picks.poll();
                if (pick == null) {
                    throw new StepFailed("missing scripted blight for " + this);
                }
                CardCollection candidates = CardLists.getValidCards(payer.getCardsIn(ZoneType.Battlefield),
                        "Creature.YouCtrl".split(";"), payer, ability.getHostCard(), ability);
                Card card = (Card) resolvePick(pick, List.copyOf(candidates));
                return super.payAsDecided(payer, PaymentDecision.card(card), ability, effect);
            }
        }

        static ArrayDeque<JsonObject> costPicks(JsonObject step, String key) {
            ArrayDeque<JsonObject> picks = new ArrayDeque<>();
            step.getAsJsonArray(key).forEach(pick -> picks.add(pick.getAsJsonObject()));
            return picks;
        }

        SpellAbility withCostPayments(SpellAbility ability, JsonObject step) {
            boolean hasReturn = step.has("return-to-hand-cost");
            boolean hasProcess = step.has("process");
            boolean hasSacrifice = step.has("sacrifice-cost");
            boolean hasStation = step.has("station");
            String crew = step.has("crew") ? "crew" : step.has("saddle") ? "saddle" : null;
            // A permission to cast a card for counters too adds them as the cost is paid.
            String raise = ability.getParamOrDefault("RaiseCost", "");
            boolean raisesCounters = raise.startsWith("RemoveAnyCounter<");
            // The AI declines to pay a cost of X counters where X is 0, so the script pays any such X.
            boolean paysXCounters = ability.getPayCosts() != null
                    && ability.getPayCosts().getCostParts().stream()
                    .anyMatch(part -> (part instanceof CostRemoveAnyCounter || part instanceof CostRemoveCounter)
                            && !part.payCostFromSource() && "X".equals(part.getAmount()));
            // With one permanent that has a counter, Vellum asks nothing about which gives it
            // up, and the AI may keep it and not activate.
            boolean oneSource = ability.getPayCosts() != null
                    && ability.getPayCosts().getCostParts().stream()
                    .anyMatch(part -> part instanceof CostRemoveAnyCounter && !part.payCostFromSource()
                            && CardLists.getValidCards(ability.getActivatingPlayer().getCardsIn(ZoneType.Battlefield),
                                    part.getType().split(";"), ability.getActivatingPlayer(), ability.getHostCard(), ability)
                            .stream().filter(card -> card.hasCounters()).count() == 1);
            boolean hasCounters = raisesCounters || paysXCounters || oneSource
                    || step.has("remove-counters-among");
            // `cast` has already scripted the exile an evoke or escape cost takes, and expects
            // its own picks to be used up.
            boolean hasExile = step.has("exile-cost") && exilePayment == null;
            boolean hasDiscard = step.has("discard-cost");
            boolean hasChoice = step.has("choose-cost");
            boolean hasTapChosen = step.has("tap-chosen");
            boolean hasBehold = step.has("behold");
            boolean hasUnattach = step.has("unattach-cost") && !costPicks(step, "unattach-cost").isEmpty();
            if (!hasBehold && !hasTapChosen && !hasReturn && !hasProcess && !hasSacrifice && !hasStation && crew == null && !hasCounters && !hasExile && !hasDiscard && !hasChoice && !hasUnattach) {
                return ability;
            }
            Cost payment = ability.getPayCosts().copy();
            if (hasUnattach) {
                ArrayDeque<JsonObject> picks = costPicks(step, "unattach-cost");
                payment.getCostParts().replaceAll(part -> part instanceof CostUnattach unattach
                        ? new ScriptedUnattach(unattach, picks) : part);
            }
            if (hasReturn) {
                ArrayDeque<JsonObject> picks = costPicks(step, "return-to-hand-cost");
                payment.getCostParts().replaceAll(part -> part instanceof CostReturn returning && !returning.payCostFromSource()
                        ? new ScriptedReturn(returning, picks) : part);
                returnPayment = picks;
            }
            if (hasProcess) {
                // "Put a card an opponent owns from exile into that player's graveyard": the AI
                // would choose the card with the greatest power.
                ArrayDeque<JsonObject> picks = costPicks(step, "process");
                payment.getCostParts().replaceAll(part -> part instanceof CostExiledMoveToGrave moving
                        ? new ScriptedProcess(moving, picks) : part);
            }
            if (hasSacrifice) {
                ArrayDeque<JsonObject> picks = costPicks(step, "sacrifice-cost");
                // "Sacrifice one or more artifacts" costs X artifacts in Forge, whose AI would
                // choose X. The picks say how many.
                if (payment.getCostParts().stream().anyMatch(part -> part instanceof CostSacrifice sac && "X".equals(sac.getAmount()))) {
                    ability.setXManaCostPaid(picks.size());
                }
                payment.getCostParts().replaceAll(part -> part instanceof CostForage ? new ScriptedForage(picks)
                        : part instanceof CostSacrifice sac && !sac.payCostFromSource()
                        ? new ScriptedSacrifice(sac, picks) : part);
                // "Sacrifice half the lands you control, rounded up": a static ability of a
                // permanent card adds the cost as it is paid, and the AI would choose the lands.
                // Pay the same cost as the spell's own instead, with the script's choice
                // (`withoutPrintedCost`).
                if (payment.getCostParts().stream().noneMatch(part ->
                        part instanceof ScriptedSacrifice || part instanceof ScriptedForage)) {
                    for (var raised : ability.getHostCard().getStaticAbilities()) {
                        if (!raisesOwnSacrifice(raised)) {
                            continue;
                        }
                        for (CostPart part : new Cost(raised.getParam("Cost"), false).getCostParts()) {
                            if (part instanceof CostSacrifice sac) {
                                payment.getCostParts().add(new ScriptedSacrifice(sac, picks, true));
                            }
                        }
                    }
                }
                sacrificePayment = picks;
            }
            if (hasExile) {
                // "Exile a creature you control": the AI would choose the creature.
                ArrayDeque<JsonObject> picks = costPicks(step, "exile-cost");
                // "Craft with one or more Dinosaurs" exiles X of them, and the picks say how many.
                if (payment.getCostParts().stream().anyMatch(part -> part instanceof CostExile exile && "X".equals(exile.getAmount()))) {
                    ability.setXManaCostPaid(picks.size());
                }
                payment.getCostParts().replaceAll(part -> part instanceof CostForage ? new ScriptedForage(picks)
                        : part instanceof CostExileFromStack spells ? new ScriptedExileFromStack(spells, picks)
                        : part instanceof CostExile exile && !exile.payCostFromSource()
                        ? new ScriptedExile(exile, picks) : part);
            }
            if (hasDiscard) {
                // "Discard a card": the AI would choose the card, or decline to discard one.
                ArrayDeque<JsonObject> picks = costPicks(step, "discard-cost");
                payment.getCostParts().replaceAll(part -> part instanceof CostDiscard discard && !discard.payCostFromSource()
                        ? new ScriptedCostDiscard(discard, picks) : part);
            }
            if (hasStation) {
                // CR 702.184a: station's cost is "Tap another untapped creature you control". The
                // AI would choose the creature, so replay the one Vellum's player chose.
                ArrayDeque<JsonObject> picks = costPicks(step, "station");
                payment.getCostParts().replaceAll(part -> part instanceof CostTapType tap && !tap.payCostFromSource()
                        ? new ScriptedTapType(tap, picks) : part);
            }
            if (hasTapChosen) {
                // "Tap an untapped Wizard you control": the AI would choose the permanents.
                ArrayDeque<JsonObject> picks = costPicks(step, "tap-chosen");
                // "Tap any number of untapped creatures you control" taps X of them in Forge, whose
                // AI would choose X. The picks say how many.
                if (payment.getCostParts().stream().anyMatch(part -> part instanceof CostTapType tap && "X".equals(tap.getAmount()))) {
                    ability.setXManaCostPaid(picks.size());
                }
                payment.getCostParts().replaceAll(part -> part instanceof CostTapType tap && !tap.payCostFromSource()
                        ? new ScriptedTapType(tap, picks) : part);
            }
            if (crew != null) {
                // CR 702.122a, CR 702.171a: "Tap any number of other untapped creatures you
                // control with total power N or greater", and teamwork's cost (CR 702.194a). The AI
                // would choose them.
                ArrayDeque<JsonObject> picks = costPicks(step, crew);
                payment.getCostParts().replaceAll(part -> part instanceof CostTeamwork teamwork
                        ? new ScriptedTeamwork(teamwork, picks)
                        : part instanceof CostTapType tap && !tap.payCostFromSource()
                        ? new ScriptedTapType(tap, picks) : part);
            }
            if (hasCounters) {
                // Vellum asks nothing where there is one way to pay, so there may be no picks.
                ArrayDeque<JsonObject> picks = step.has("remove-counters-among")
                        ? costPicks(step, "remove-counters-among") : new ArrayDeque<>();
                if (raisesCounters) {
                    // Pay the same cost as the spell's own instead, with the script's choices.
                    payment.add(new Cost(raise, false));
                    ability.getMapParams().remove("RaiseCost");
                }
                payment.getCostParts().replaceAll(part -> part instanceof CostRemoveAnyCounter counters && !counters.payCostFromSource()
                        ? new ScriptedCounters(counters, picks)
                        : part instanceof CostRemoveCounter fixed && !fixed.payCostFromSource()
                        && (!picks.isEmpty() || "X".equals(fixed.getAmount()))
                        ? new ScriptedFixedCounter(fixed, picks) : part);
            }
            if (hasChoice) {
                // "Choose a creature you control or a warped creature card you own in exile" is a
                // reveal from every zone in Forge, which a static ability of the card adds as the
                // cost is paid, and for which the AI chooses a card in its hand. Pay the same
                // cost as the spell's own instead, with the script's choice.
                ArrayDeque<JsonObject> picks = costPicks(step, "choose-cost");
                boolean found = false;
                // "Choose a creature you control or reveal a creature card from your hand" is one
                // reveal from both zones, which the spell's own cost has.
                for (int i = 0; i < payment.getCostParts().size(); i++) {
                    if (payment.getCostParts().get(i) instanceof CostReveal choice
                            && choice.getRevealFrom().size() == 2
                            && choice.getRevealFrom().contains(ZoneType.Hand)
                            && choice.getRevealFrom().contains(ZoneType.Battlefield)) {
                        payment.getCostParts().set(i, new ScriptedChoice(choice, picks, "Hand,Battlefield"));
                        found = true;
                    }
                }
                for (var raised : ability.getHostCard().getStaticAbilities()) {
                    if (!raised.checkMode(forge.game.staticability.StaticAbilityMode.RaiseCost)
                            || !raised.getParamOrDefault("Cost", "").startsWith("ChooseCard<")) {
                        continue;
                    }
                    for (CostPart part : new Cost(raised.getParam("Cost"), false).getCostParts()) {
                        if (part instanceof CostReveal choice) {
                            payment.getCostParts().add(new ScriptedChoice(choice, picks, "All"));
                            found = true;
                        }
                    }
                    raised.putParam("Cost", "0");
                }
                if (!found) {
                    throw new StepFailed("Forge has no cost that chooses for " + ability);
                }
            }
            if (hasBehold) {
                // "Behold an Elf and exile it": a static ability of the card adds the cost as it is
                // paid, and the AI would exile the worst creature. Pay the same cost as the spell's
                // own instead, with the script's choice (`withoutPrintedCost`).
                ArrayDeque<JsonObject> picks = costPicks(step, "behold");
                boolean found = false;
                for (var raised : ability.getHostCard().getStaticAbilities()) {
                    if (!raised.checkMode(forge.game.staticability.StaticAbilityMode.RaiseCost)
                            || !raised.getParamOrDefault("Cost", "").startsWith("BeholdExile<")) {
                        continue;
                    }
                    for (CostPart part : new Cost(raised.getParam("Cost"), false).getCostParts()) {
                        if (part instanceof CostBeholdExile behold) {
                            payment.getCostParts().add(new ScriptedBeholdExile(behold, picks));
                            found = true;
                        }
                    }
                }
                if (!found) {
                    throw new StepFailed("Forge has no cost that beholds and exiles for " + ability);
                }
            }
            ability.setPayCosts(payment);
            return ability;
        }

        /** Whether `raised` adds one sacrifice to the cost of its own card, whatever the cast. */
        static boolean raisesOwnSacrifice(forge.game.staticability.StaticAbility raised) {
            return raised.checkMode(forge.game.staticability.StaticAbilityMode.RaiseCost)
                    && "Card.Self".equals(raised.getParam("ValidCard"))
                    && !raised.hasParam("Amount")
                    && raised.getParamOrDefault("Cost", "").startsWith("Sac<");
        }

        /**
         * Takes away the static ability that adds "behold an Elf and exile it", "blight X" or a
         * sacrifice to the cost of `spell`, whose own cost says it by now (`withCostPayments`,
         * `withAdditionalCostChoice`). The card on the stack is a
         * new object with the ability its script lists, so this waits until Forge has moved it.
         */
        static void withoutPrintedCost(SpellAbility spell) {
            boolean sacrifices = spell.getPayCosts().getCostParts().stream()
                    .anyMatch(part -> part instanceof ScriptedSacrifice sac && sac.raised);
            for (var raised : spell.getHostCard().getStaticAbilities()) {
                String cost = raised.getParamOrDefault("Cost", "");
                if (cost.startsWith("BeholdExile<") || cost.startsWith("Blight<")
                        || sacrifices && raisesOwnSacrifice(raised)) {
                    raised.putParam("Cost", "0");
                }
            }
        }

        static boolean paysPrintedCostAsScripted(SpellAbility spell) {
            return spell.getPayCosts() != null && spell.getPayCosts().getCostParts().stream()
                    .anyMatch(part -> part instanceof ScriptedBeholdExile || part instanceof ScriptedBlight
                            || part instanceof ScriptedSacrifice sac && sac.raised);
        }

        /** The object an additional cost beholds and exiles, which Vellum's player picked. */
        private final class ScriptedBeholdExile extends CostBeholdExile {
            private final ArrayDeque<JsonObject> picks;

            ScriptedBeholdExile(CostBeholdExile cost, ArrayDeque<JsonObject> picks) {
                super(cost.getAmount(), cost.getType(), cost.getTypeDescription());
                this.picks = picks;
            }

            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                if ((ICostVisitor<?>) visitor instanceof AiCostDecision) {
                    return (T) PaymentDecision.number(0);
                }
                return super.accept(visitor);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                CardCollection candidates = CardLists.getValidCards(payer.getCardsIn(getRevealFrom()),
                        getType().split(";"), payer, ability.getHostCard(), ability);
                return super.payAsDecided(payer, scriptedCostCards(this, ability, candidates, picks), ability, effect);
            }
        }

        /** The object an additional cost chooses, which Vellum's player picked. */
        private final class ScriptedChoice extends CostReveal {
            private final ArrayDeque<JsonObject> picks;

            ScriptedChoice(CostReveal cost, ArrayDeque<JsonObject> picks, String zones) {
                super(cost.getAmount(), cost.getType(), cost.getTypeDescription(), zones);
                this.picks = picks;
            }

            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                if ((ICostVisitor<?>) visitor instanceof AiCostDecision) {
                    return (T) PaymentDecision.number(0);
                }
                return super.accept(visitor);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                CardCollection candidates = CardLists.getValidCards(payer.getCardsIn(getRevealFrom()),
                        getType().split(";"), payer, ability.getHostCard(), ability);
                return super.payAsDecided(payer, scriptedCostCards(this, ability, candidates, picks), ability, effect);
            }
        }

        // Crew can remove a specified kind of counter from a permanent the player chooses.
        // Let Forge pay the cost on the chosen permanent instead of the AI's preferred one.
        private final class ScriptedFixedCounter extends CostRemoveCounter {
            private final ArrayDeque<JsonObject> picks;

            ScriptedFixedCounter(CostRemoveCounter cost, ArrayDeque<JsonObject> picks) {
                super(cost.getAmount(), cost.counter, cost.getType(), cost.getTypeDescription(), cost.zone, cost.oneOrMore);
                this.picks = picks;
            }

            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                if ("X".equals(getAmount()) && (ICostVisitor<?>) visitor instanceof AiCostDecision) {
                    // The AI declines to pay X counters. The script says what pays them.
                    return (T) PaymentDecision.number(0);
                }
                return super.accept(visitor);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                int left = getAbilityAmount(ability);
                List<Card> candidates = CardLists.getValidCards(payer.getCardsIn(ZoneType.Battlefield),
                        getType().split(";"), payer, ability.getHostCard(), ability).stream()
                        .filter(card -> counter != null || card.getNumAllCounters() >= getAbilityAmount(ability))
                        .collect(Collectors.toList());
                GameEntityCounterTable table = new GameEntityCounterTable();
                // Vellum asks nothing where one permanent alone can give them all, or X is 0.
                Card chosen = picks.isEmpty() ? (candidates.isEmpty() ? null : candidates.get(0))
                        : (Card) resolvePick(picks.remove(), candidates);
                if (left > 0 && chosen == null) {
                    throw new StepFailed("no permanent has the counters for " + this);
                }
                if (counter != null) {
                    table.put(null, chosen, counter, left);
                } else if (left > 0) {
                    // "Remove X counters from an artifact or creature you control", of any kinds.
                    for (CounterType kind : List.copyOf(chosen.getCounters().elementSet())) {
                        int taken = Math.min(left, chosen.getCounters(kind));
                        if (taken > 0) {
                            table.put(null, chosen, kind, taken);
                            left -= taken;
                        }
                    }
                }
                return super.payAsDecided(payer, PaymentDecision.counters(table), ability, effect);
            }
        }

        /**
         * "Remove two +1/+1 counters from among artifacts you control", or six of any kinds from
         * among creatures: each scripted pick takes one counter from its permanent. Vellum stops
         * asking once there is one way to pay the rest, so counters with no pick left come from
         * the permanents that still have one. A pick never says which of two kinds it takes
         * (`refuse_cost_choice`), so its permanent has one kind.
         */
        private final class ScriptedCounters extends CostRemoveAnyCounter {
            private final ArrayDeque<JsonObject> picks;

            ScriptedCounters(CostRemoveAnyCounter cost, ArrayDeque<JsonObject> picks) {
                super(cost.getAmount(), cost.counter, cost.getType(), cost.getTypeDescription(), cost.oneOrMore);
                this.picks = picks;
            }

            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                if ((ICostVisitor<?>) visitor instanceof AiCostDecision) {
                    // The AI refuses to pay with counters it would rather keep. The script says
                    // which are paid when the cost is.
                    return (T) PaymentDecision.number(0);
                }
                return super.accept(visitor);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                CardCollection candidates = CardLists.getValidCards(payer.getCardsIn(ZoneType.Battlefield),
                        getType().split(";"), payer, ability.getHostCard(), ability);
                GameEntityCounterTable table = new GameEntityCounterTable();
                for (int i = 0; i < getAbilityAmount(ability); i++) {
                    List<Card> left = candidates.stream()
                            .filter(card -> kindLeft(card, table) != null)
                            .collect(Collectors.toList());
                    JsonObject pick = picks.poll();
                    if (left.isEmpty()) {
                        throw new StepFailed("no counter left to remove for " + this);
                    }
                    Card card = pick == null ? left.get(0) : (Card) resolvePick(pick, left);
                    table.put(null, card, kindLeft(card, table), 1);
                }
                return super.payAsDecided(payer, PaymentDecision.counters(table), ability, effect);
            }

            /** A kind of counter the cost can still take from `card` beside those in `table`. */
            private CounterType kindLeft(Card card, GameEntityCounterTable table) {
                if (counter != null) {
                    return card.getCounters(counter) > table.get(null, card, counter) ? counter : null;
                }
                return card.getCounters().elementSet().stream()
                        .filter(type -> card.getCounters(type) > table.get(null, card, type))
                        .findFirst().orElse(null);
            }
        }

        /** The AI chooses what to return internally. Use the script's choice when Forge pays. */
        private final class ScriptedReturn extends CostReturn {
            private final ArrayDeque<JsonObject> picks;

            ScriptedReturn(CostReturn cost, ArrayDeque<JsonObject> picks) {
                super(cost.getAmount(), cost.getType(), cost.getTypeDescription());
                this.picks = picks;
            }

            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                if ((ICostVisitor<?>) visitor instanceof AiCostDecision) {
                    // Forge's AI skips targets when choosing what to return. The script can
                    // legally return a target and validates its choice when the cost is paid.
                    return (T) PaymentDecision.number(0);
                }
                return super.accept(visitor);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                CardCollection candidates = CardLists.getValidCards(payer.getCardsIn(ZoneType.Battlefield),
                        getType().split(";"), payer, ability.getHostCard(), ability);
                return super.payAsDecided(payer, scriptedCostCards(this, ability, candidates, picks), ability, effect);
            }
        }

        private final class ScriptedUnattach extends CostUnattach {
            private final ArrayDeque<JsonObject> picks;

            ScriptedUnattach(CostUnattach cost, ArrayDeque<JsonObject> picks) {
                super(cost.getType(), cost.getTypeDescription());
                this.picks = picks;
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                Card host = ability.getHostCard();
                CardCollection candidates = new CardCollection(game.getCardsIn(ZoneType.Battlefield).stream()
                        .filter(c -> host.equals(c.getEntityAttachedTo()))
                        .toList());
                return super.payAsDecided(payer, scriptedCostCards(this, ability, candidates, picks), ability, effect);
            }
        }

        /** Replays the exiled cards that Vellum put into their owners' graveyards for a cost. */
        private final class ScriptedProcess extends CostExiledMoveToGrave {
            private final ArrayDeque<JsonObject> picks;

            ScriptedProcess(CostExiledMoveToGrave cost, ArrayDeque<JsonObject> picks) {
                super(cost.getAmount(), cost.getType(), cost.getTypeDescription());
                this.picks = picks;
            }

            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                if ((ICostVisitor<?>) visitor instanceof AiCostDecision) {
                    // The script's choice is applied when the cost is paid.
                    return (T) PaymentDecision.number(0);
                }
                return super.accept(visitor);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                CardCollection candidates = CardLists.getValidCards(payer.getGame().getCardsIn(ZoneType.Exile),
                        getType().split(";"), payer, ability.getHostCard(), ability);
                return super.payAsDecided(payer, scriptedCostCards(this, ability, candidates, picks), ability, effect);
            }
        }

        /** Replays the cards Vellum discarded for an activated ability's cost. */
        private final class ScriptedCostDiscard extends CostDiscard {
            private final ArrayDeque<JsonObject> picks;

            ScriptedCostDiscard(CostDiscard cost, ArrayDeque<JsonObject> picks) {
                super(cost.getAmount(), cost.getType(), cost.getTypeDescription());
                this.picks = picks;
            }

            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                if ((ICostVisitor<?>) visitor instanceof AiCostDecision) {
                    // The script's choice is applied when the cost is paid.
                    return (T) PaymentDecision.number(0);
                }
                return super.accept(visitor);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                CardCollection candidates = CardLists.getValidCards(payer.getCardsIn(ZoneType.Hand),
                        discardTypes(this), payer, ability.getHostCard(), ability);
                return super.payAsDecided(payer, scriptedCostCards(this, ability, candidates, picks), ability, effect);
            }
        }

        /** The AI chooses what to sacrifice internally. Use the script's choice when Forge pays. */
        private final class ScriptedSacrifice extends CostSacrifice {
            private final ArrayDeque<JsonObject> picks;

            /** A static ability of the card adds this cost in Forge (`withCostPayments`). */
            private final boolean raised;

            ScriptedSacrifice(CostSacrifice cost, ArrayDeque<JsonObject> picks) {
                this(cost, picks, false);
            }

            ScriptedSacrifice(CostSacrifice cost, ArrayDeque<JsonObject> picks, boolean raised) {
                super(cost.getAmount(), cost.getType(), cost.getTypeDescription());
                this.picks = picks;
                this.raised = raised;
            }

            /**
             * The AI gives up a cast rather than sacrifice a permanent the spell targets
             * (`ComputerUtilCost.paymentChoicesWithoutTargets`), which the rules allow. So it
             * isn't asked, and `payAsDecided` takes the script's picks.
             */
            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                if ((ICostVisitor<?>) visitor instanceof AiCostDecision) {
                    return (T) PaymentDecision.number(0);
                }
                return super.accept(visitor);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                // "+WithDifferentNames" is no property of a card: `scriptedCostCards` reads it.
                String type = getType().replace(DIFFERENT_NAMES, "");
                CardCollection candidates = CardLists.getValidCards(payer.getCardsIn(ZoneType.Battlefield),
                        type.split(";"), payer, ability.getHostCard(), ability);
                candidates = CardLists.filter(candidates, CardPredicates.canBeSacrificedBy(ability, effect));
                return super.payAsDecided(payer, scriptedCostCards(this, ability, candidates, picks), ability, effect);
            }
        }

        /** "Sacrifice all permanents you control" as a cost, which Forge's AI never pays. */
        private final class SacrificeAll extends CostSacrifice {
            SacrificeAll(CostSacrifice cost) {
                super(cost.getAmount(), cost.getType(), cost.getTypeDescription());
            }

            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                if ((ICostVisitor<?>) visitor instanceof AiCostDecision) {
                    return (T) PaymentDecision.number(0);
                }
                return super.accept(visitor);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                CardCollection all = CardLists.getValidCards(payer.getCardsIn(ZoneType.Battlefield),
                        getType().split(";"), payer, ability.getHostCard(), ability);
                all = CardLists.filter(all, CardPredicates.canBeSacrificedBy(ability, effect));
                return super.payAsDecided(payer, PaymentDecision.card(all), ability, effect);
            }
        }

        /**
         * Replays the Food or the three cards that Vellum foraged with. The AI sacrifices a Food
         * wherever it has one.
         */
        private final class ScriptedForage extends CostForage {
            private final ArrayDeque<JsonObject> picks;

            ScriptedForage(ArrayDeque<JsonObject> picks) {
                this.picks = picks;
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                CardCollection candidates = new CardCollection(payer.getCardsIn(ZoneType.Graveyard));
                candidates.addAll(CardLists.filter(payer.getCardsIn(ZoneType.Battlefield), CardPredicates.isType("Food")));
                CardCollection chosen = new CardCollection();
                for (JsonObject pick : picks) {
                    Card card = (Card) resolvePick(pick, List.copyOf(candidates));
                    candidates.remove(card);
                    chosen.add(card);
                }
                picks.clear();
                return super.payAsDecided(payer, PaymentDecision.card(chosen), ability, effect);
            }
        }

        /** Replays the creatures Vellum chose when the AI pays conspire's tap cost. */
        private final class ScriptedConspire extends CostTapType {
            ScriptedConspire(CostTapType cost) {
                super(cost.getAmount(), cost.getType(), cost.getTypeDescription(), !cost.canTapSource);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                CardCollection candidates = CardLists.getValidCards(payer.getCardsIn(ZoneType.Battlefield),
                        getType().split(";"), payer, ability.getHostCard(), ability);
                candidates = CardLists.filter(candidates, CardPredicates.UNTAPPED);
                return super.payAsDecided(payer, scriptedCostCards(this, ability, candidates, conspirePayment), ability, effect);
            }
        }

        /**
         * Replays the permanents Vellum chose when the AI pays a replicate cost that taps them,
         * "Replicate—Tap an untapped Dalek you control". Forge adds the cost once for each payment and
         * merges equal parts into a new one, which would lose the picks. It merges only an amount of
         * digits alone, so "+1", which it still counts as 1, keeps each payment apart with its own picks.
         */
        private final class ScriptedReplicateTap extends CostTapType {
            ScriptedReplicateTap(CostTapType cost) {
                super("+" + cost.getAmount(), cost.getType(), cost.getTypeDescription(), !cost.canTapSource);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                CardCollection candidates = CardLists.getValidCards(payer.getCardsIn(ZoneType.Battlefield),
                        getType().split(";"), payer, ability.getHostCard(), ability);
                candidates = CardLists.filter(candidates, CardPredicates.UNTAPPED);
                // Vellum asks nothing once every permanent left must pay, so any of them does.
                PaymentDecision scripted = conspirePayment.isEmpty()
                        ? PaymentDecision.card(new CardCollection(
                                candidates.subList(0, Math.min(getAbilityAmount(ability), candidates.size()))))
                        : scriptedCostCards(this, ability, candidates, conspirePayment);
                return super.payAsDecided(payer, scripted, ability, effect);
            }
        }

        /** Replays the creatures Vellum chose when the AI pays an activated ability's tap cost. */
        private final class ScriptedTapType extends CostTapType {
            private final ArrayDeque<JsonObject> picks;

            ScriptedTapType(CostTapType cost, ArrayDeque<JsonObject> picks) {
                super(cost.getAmount(), cost.getType(), cost.getTypeDescription(), !cost.canTapSource);
                this.picks = picks;
            }

            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                if ((ICostVisitor<?>) visitor instanceof AiCostDecision) {
                    // The AI would choose the creature itself; the script's choice is applied
                    // when the cost is paid.
                    return (T) PaymentDecision.number(0);
                }
                return super.accept(visitor);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                // Crew's and saddle's type ends in "+withTotalPowerGE2", which is no card filter.
                String[] type = getType().split("\\+withTotalPowerGE");
                CardCollection candidates = CardLists.getValidCards(payer.getCardsIn(ZoneType.Battlefield),
                        type[0].split(";"), payer, ability.getHostCard(), ability);
                candidates = CardLists.filter(candidates, CardPredicates.UNTAPPED);
                if (type.length == 1) {
                    return super.payAsDecided(payer, scriptedCostCards(this, ability, candidates, picks), ability, effect);
                }
                return super.payAsDecided(payer, tappedForPower(candidates, picks), ability, effect);
            }
        }

        /** As many of the creatures as Vellum's player tapped for a cost measured in total power. */
        private PaymentDecision tappedForPower(CardCollection candidates, ArrayDeque<JsonObject> picks) {
            CardCollection chosen = new CardCollection();
            for (JsonObject pick : picks) {
                Card card = (Card) resolvePick(pick, List.copyOf(candidates));
                candidates.remove(card);
                chosen.add(card);
            }
            picks.clear();
            return PaymentDecision.card(chosen);
        }

        /**
         * Replays the creatures Vellum tapped for teamwork. Forge's "becomes tapped to pay a teamwork
         * cost" triggers ask whether the cost being paid is a CostTeamwork, so this is one.
         */
        private final class ScriptedTeamwork extends CostTeamwork {
            private final ArrayDeque<JsonObject> picks;

            ScriptedTeamwork(CostTeamwork cost, ArrayDeque<JsonObject> picks) {
                super(cost.getType().split("\\+withTotalPowerGE")[1]);
                this.picks = picks;
            }

            @Override
            @SuppressWarnings("unchecked")
            public <T> T accept(ICostVisitor<T> visitor) {
                if ((ICostVisitor<?>) visitor instanceof AiCostDecision) {
                    return (T) PaymentDecision.number(0);
                }
                return super.accept(visitor);
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                CardCollection creatures = CardLists.getValidCards(payer.getCardsIn(ZoneType.Battlefield),
                        "Creature.YouCtrl", payer, ability.getHostCard(), ability);
                creatures = CardLists.filter(creatures, CardPredicates.UNTAPPED);
                return super.payAsDecided(payer, tappedForPower(creatures, picks), ability, effect);
            }
        }

        /** Takes the scripted discard when Forge pays a resolving ability's cost. */
        private final class ScriptedDiscard extends CostDiscard {
            ScriptedDiscard(CostDiscard cost) {
                super(cost.getAmount(), cost.getType(), cost.getTypeDescription());
            }

            @Override
            public boolean payAsDecided(Player payer, PaymentDecision decision, SpellAbility ability, boolean effect) {
                JsonObject pick = takeFor(payer, "discard");
                if (pick != null) {
                    Card card = (Card) resolvePick(pick, List.copyOf(payer.getCardsIn(ZoneType.Hand)));
                    decision = PaymentDecision.card(card);
                }
                return super.payAsDecided(payer, decision, ability, effect);
            }
        }

        /** Promises a gift to the opponent Vellum chose; Forge's AI promises it at random. */
        private static final class ScriptedPromise extends CostPromiseGift {
            private final Player recipient;

            ScriptedPromise(Player recipient) {
                this.recipient = recipient;
            }

            @Override
            public PlayerCollection getPotentialPlayers(Player payer, SpellAbility ability) {
                return new PlayerCollection(recipient);
            }
        }

        /** Has `spell`'s payment promise its gift to the player that `pick` names. */
        void scriptPromise(SpellAbility spell, JsonObject pick) {
            Player recipient = game.getRegisteredPlayers().get(pick.get("player").getAsInt());
            Cost payment = spell.getPayCosts().copy();
            payment.getCostParts().replaceAll(part -> part instanceof CostPromiseGift
                    ? new ScriptedPromise(recipient) : part);
            spell.setPayCosts(payment);
        }

        /** How Forge's scripts say that no two cards of a cost share a name. */
        private static final String DIFFERENT_NAMES = "+WithDifferentNames";

        PaymentDecision scriptedCostCards(CostPartWithList cost, SpellAbility ability, CardCollection candidates,
                ArrayDeque<JsonObject> picks) {
            CardCollection chosen = new CardCollection();
            int amount = cost.getAbilityAmount(ability);
            if (cost.getType().contains(SAME_NAME)) {
                CardCollection all = candidates;
                candidates = CardLists.filter(all,
                        card -> all.anyMatch(other -> other != card && other.sharesNameWith(card)));
            }
            for (int i = 0; i < amount; i++) {
                JsonObject pick = picks.poll();
                // Vellum asks nothing about the last cards when every candidate left must pay.
                if (pick == null && candidates.size() == amount - i) {
                    chosen.addAll(candidates);
                    break;
                }
                if (pick == null) {
                    throw new StepFailed("missing scripted pick for " + cost);
                }
                Card card = (Card) resolvePick(pick, List.copyOf(candidates));
                candidates.remove(card);
                if (cost.getType().contains(SAME_NAME)) {
                    candidates = CardLists.filter(candidates, other -> other.sharesNameWith(card));
                }
                if (cost.getType().contains(DIFFERENT_NAMES)) {
                    candidates = CardLists.filter(candidates, other -> !other.sharesNameWith(card));
                }
                chosen.add(card);
            }
            return PaymentDecision.card(chosen);
        }

        /**
         * `text` with the card's reference to itself written as "~": Forge says "Sacrifice this
         * artifact" where an Oracle text can say the card's name.
         */
        static String selfAsTilde(String text, String name) {
            return text.replace(name, "~")
                    .replaceAll("[Tt]his (artifact|creature|enchantment|land|permanent)", "~");
        }

        /**
         * Selects a mana ability activated at priority (CR 605.3b), as Lion's Eye Diamond's.
         */
        SpellAbility manaAbility(Player player, JsonObject step) {
            String selector = step.get("ability").getAsString();
            if (step.has("from_effect")) {
                return effectManaAbility(player, selector);
            }
            String name = step.get("card").getAsString();
            // Of several permanents with the name, one that is tapped already can't pay {T}, as the
            // first of two Brass Infiniscopes can't once it has made its mana.
            SpellAbility unpayable = null;
            List<String> seen = new ArrayList<>();
            // A player may tap a land of another player that an effect lets them (CR 106.12), after
            // any of their own with the name.
            List<Card> candidates = new ArrayList<>();
            player.getCardsIn(ZoneType.Battlefield).forEach(candidates::add);
            for (Player other : player.getOpponents()) {
                other.getLandsInPlay().forEach(candidates::add);
            }
            for (Card card : candidates) {
                if (!named(card, name)) {
                    continue;
                }
                // The copy Forge makes for that player holds what the effect says of the mana.
                Iterable<SpellAbility> abilities = card.getController() == player ? card.getManaAbilities()
                        : card.getAllPossibleAbilities(player, true).stream()
                                .filter(SpellAbility::isManaAbility).toList();
                for (SpellAbility sa : abilities) {
                    seen.add(sa.toString());
                    if (!matchesManaSelector(selfAsTilde(sa.toString(), name), selfAsTilde(selector, name))) {
                        continue;
                    }
                    sa.setActivatingPlayer(player);
                    if (!card.isTapped() || !sa.getPayCosts().hasTapCost()) {
                        return sa;
                    }
                    if (unpayable == null) {
                        unpayable = sa;
                    }
                }
            }
            if (unpayable != null) {
                return unpayable;
            }
            throw new StepFailed("Forge offers no mana ability of " + name + " matching " + selector + "; it offers " + seen);
        }

        /**
         * Whether Forge's description `text` of a mana ability matches `selector`. Forge can
         * list cost parts in another order than Oracle text (for example "{T}, Tap ..., Pay 2
         * life:" for "{T}, Pay 2 life, Tap"). It says "Remove any number of charge counters" where
         * Oracle text says "Remove X charge counters" and the rest of the ability counts X.
         */
        private static boolean matchesManaSelector(String text, String selector) {
            if (selector.contains("Remove X ") && text.contains("Remove any number of ")) {
                return matchesManaSelector(text.replace("Remove any number of ", "Remove X "), selector);
            }
            if (text.contains(selector)) {
                return true;
            }
            int colon = text.indexOf(':');
            if (colon < 0 || selector.contains(":") || !selector.contains(", ")) {
                return false;
            }
            String cost = text.substring(0, colon);
            for (String part : selector.split(", ")) {
                if (!cost.contains(part)) {
                    return false;
                }
            }
            return true;
        }

        /**
         * The mana ability of an effect that lets `player` pay life for mana (CR 117.1d), which Forge
         * keeps on a card in the command zone.
         */
        SpellAbility effectManaAbility(Player player, String selector) {
            List<String> seen = new ArrayList<>();
            for (Card effect : player.getCardsIn(ZoneType.Command)) {
                for (SpellAbility sa : effect.getManaAbilities()) {
                    seen.add(sa.toString());
                    if (sa.toString().contains(selector)) {
                        sa.setActivatingPlayer(player);
                        return sa;
                    }
                }
            }
            throw new StepFailed("Forge offers no effect's mana ability matching " + selector + "; it offers " + seen);
        }

        /**
         * The effect of a card called `name` that gives `player` an ability to activate, which Forge
         * keeps in the command zone as a card called "[name]'s Effect". Forge makes one for each time
         * the card resolved, and the first that can be paid for is taken.
         */
        Card effectOf(Player player, String name, JsonObject step) {
            for (Card effect : player.getCardsIn(ZoneType.Command)) {
                if (effect.getName().startsWith(name) && !offeredBy(player, effect, step).isEmpty()) {
                    return effect;
                }
            }
            throw new StepFailed("Forge keeps no effect of " + name + " that p" + seat(player) + " can pay for");
        }

        /** The activated abilities other than mana abilities that `card` offers `player` now. */
        List<SpellAbility> offeredBy(Player player, Card card, JsonObject step) {
            List<SpellAbility> offered = new ArrayList<>();
            for (SpellAbility sa : card.getAllPossibleAbilities(player, true)) {
                if (sa.isSpell() || sa.isLandAbility() || sa.isManaAbility()) {
                    continue;
                }
                sa.setActivatingPlayer(player);
                // An ability with a turn limit can remain in the card's list after use.
                if (step.has("once_each_turn") && !sa.canPlay()) {
                    continue;
                }
                offered.add(sa);
            }
            return offered;
        }

        /**
         * A permanent called `name` that another player controls and `player` may activate an
         * ability of, as "Any player may activate this ability" says, where `player` controls none.
         */
        Card permanentOfAnother(Player player, String name, JsonObject step) {
            Card found = null;
            for (Card card : game.getCardsIn(ZoneType.Battlefield)) {
                if (!named(card, name)) {
                    continue;
                }
                if (card.getController() == player) {
                    return null;
                }
                if (found == null && !offeredBy(player, card, step).isEmpty()) {
                    found = card;
                }
            }
            return found;
        }

        SpellAbility activate(Player player, JsonObject step) {
            String name = step.get("card").getAsString();
            String selector = step.get("ability").getAsString();
            // An effect may let the player plot the top card of their library (CR 702.170f).
            Card theirs = permanentOfAnother(player, name, step);
            Card card = step.has("of_effect") ? effectOf(player, name, step)
                    : theirs != null ? theirs : find(player, name, ZoneType.Battlefield, ZoneType.Hand,
                            ZoneType.Graveyard, ZoneType.Exile, ZoneType.Library);
            List<SpellAbility> offered = offeredBy(player, card, step);
            // The first of two permanents with one name can be tapped or used up, so the other
            // is the one that can activate.
            if (offered.isEmpty() && card.isInZone(ZoneType.Battlefield)) {
                for (Card twin : player.getCardsIn(ZoneType.Battlefield)) {
                    if (offered.isEmpty() && twin != card && named(twin, name)) {
                        offered = offeredBy(player, twin, step);
                    }
                }
            }
            // A keyword's selector ("Equip") starts its own ability, where another ability of the
            // card may say the word: "Exile this Equipment, then return it to the battlefield".
            List<SpellAbility> starting = offered.stream()
                    // "Equip Halfling you control {1}": Forge says "you control" in the keyword,
                    // where the Oracle text is "Equip Halfling {1}".
                    .filter(sa -> sa.toString().replaceFirst("^(Equip [^{(]*?) you control \\{", "$1 {")
                            .startsWith(selector))
                    .toList();
            if (starting.isEmpty()) {
                // An animation can quote the regeneration ability it grants. Match the
                // effect after its own cost before matching words elsewhere in the text.
                starting = offered.stream()
                        .filter(sa -> sa.toString().replaceFirst("^[^:\"]+: ", "").startsWith(selector))
                        .toList();
            }
            List<SpellAbility> matches = !starting.isEmpty() ? starting : offered.stream()
                    .filter(sa -> sa.toString().contains(selector))
                    .toList();
            // Forge offers crew once for each cost. Match the payment in the replay.
            if (selector.equals("Crew") && matches.size() > 1) {
                boolean counters = step.has("remove-counters-among");
                matches = matches.stream()
                        .filter(sa -> sa.getPayCosts() != null && sa.getPayCosts().getCostParts().stream()
                                .anyMatch(part -> counters
                                        ? part instanceof CostRemoveCounter || part instanceof CostRemoveAnyCounter
                                        : part instanceof CostTapType))
                        .toList();
            }
            // The {0} copy of a power-up ability has only its cost as its description, so its effect
            // text finds the printed one alone.
            if (matches.size() == 1 && matches.get(0).isPowerUp()) {
                SpellAbility printed = matches.get(0);
                matches = offered.stream()
                        .filter(sa -> sa == printed || sa.isPowerUp() && sa.getApi() == printed.getApi()
                                && sa.getPayCosts() != null && sa.getPayCosts().getTotalMana().isZero())
                        .toList();
            }
            // "You may pay {0} rather than pay the equip/cycling cost": Forge offers the ability
            // once with each cost. Disambiguate using a following cost-choice (0 = {0}, 1 = printed),
            // or by whether Vellum tapped mana sources.
            if (matches.size() > 1) {
                if (step.has("cost-choice")) {
                    boolean wantFree = step.get("cost-choice").getAsInt() == 0;
                    List<SpellAbility> picked = matches.stream()
                            .filter(sa -> sa.toString().contains("{0}") == wantFree)
                            .toList();
                    if (picked.size() == 1) {
                        matches = picked;
                    }
                } else if (!step.has("taps") || step.getAsJsonArray("taps").isEmpty()) {
                    List<SpellAbility> free = matches.stream()
                            .filter(sa -> sa.getPayCosts() != null && sa.getPayCosts().getTotalMana().isZero())
                            .toList();
                    if (free.size() == 1) {
                        matches = free;
                    }
                } else {
                    List<SpellAbility> paid = matches.stream()
                            .filter(sa -> sa.getPayCosts() != null && !sa.getPayCosts().getTotalMana().isZero())
                            .toList();
                    if (paid.size() == 1) {
                        matches = paid;
                    }
                }
            }
            // Forge builds a description from its own script, whose wording may be older than
            // the Oracle text the selector comes from ("Exile all cards from target player's
            // graveyard" for "Exile target player's graveyard"). A card with one activated
            // ability has only that one to activate.
            // Copies of one card lend a permanent the same ability several times, so any will do.
            boolean alike = matches.stream().map(SpellAbility::toString).distinct().count() == 1;
            if (alike || offered.size() == 1) {
                SpellAbility sa = alike ? matches.get(0) : offered.get(0);
                sa = withAdditionalCostChoice(sa, step);
                Integer divided = null;
                if (step.has("unattach-cost")) {
                    ArrayDeque<JsonObject> picks = costPicks(step, "unattach-cost");
                    Card host = sa.getHostCard();
                    List<Card> attached = game.getCardsIn(ZoneType.Battlefield).stream()
                            .filter(c -> host.equals(c.getEntityAttachedTo()))
                            .toList();
                    Card unattached = null;
                    if (!picks.isEmpty()) {
                        unattached = (Card) resolvePick(picks.peek(), List.copyOf(attached));
                    } else if (attached.size() == 1) {
                        unattached = attached.get(0);
                    }
                    if (unattached != null && sa.isDividedAsYouChoose()) {
                        divided = unattached.getCMC();
                    }
                }
                prepare(player, sa, divided);
                return sa;
            }
            String problem = matches.isEmpty() ? "no ability" : "multiple abilities";
            throw new StepFailed("Forge offers " + problem + " of " + name + " matching " + selector + "; it offers " + offered);
        }

        /** Takes the casting's X and targets. A modal cast needs its modes before its targets. */
        void prepare(Player player, SpellAbility sa) {
            prepare(player, sa, null);
        }

        void prepare(Player player, SpellAbility sa, Integer divided) {
            JsonObject x = takeFollowing(player, Set.of("X"));
            if (x != null) {
                sa.setXManaCostPaid(x.get("n").getAsInt());
            }
            // The counters that lower the spell's cost are the X of its cost, which its AI would set.
            JsonObject removed = takeFollowingFor(player, "remove-counters-for-reduction");
            if (removed != null) {
                sa.setXManaCostPaid(removed.get("n").getAsInt());
            }
            if (announcesCreatureType(sa)) {
                announceCreatureType(player, sa, x == null ? 1 : x.get("n").getAsInt());
            }
            if ("Opponent".equals(sa.getParam("AnnounceType"))) {
                announceOpponent(player, sa);
            }
            JsonObject replicate = takeRepeatedCount(player);
            if (replicate != null) {
                pendingReplicate = replicate.get("n").getAsInt();
            }
            announcePayments(player, sa);
            // "Choose a number between 0 and 5" as the spell is cast: Forge's AI never announces
            // it, and Vellum asks it as X.
            announcedNumber = x != null && "ChooseNumber".equals(sa.getParam("AnnounceType"))
                    ? x.get("n").getAsInt() : null;
            givePayments(sa);
            // Forge counts nothing in the opponent's graveyard, and no payment of a multikicker
            // cost, before the spell is on the stack, so those targets are chosen there.
            if (!scriptedModes(player, sa) && !announcesOpponent(sa) && !countsKicks(sa)) {
                chooseTargets(player, sa, divided);
            }
        }

        /**
         * The creature type settled for the spell about to be cast. The card Forge moves to the
         * stack is a new one, which has to be given it.
         */
        String announcedType;

        /** The opponent settled for the ability or spell about to be played, for the same reason. */
        Player announcedOpponent;

        /** Gives the card on the stack the announced opponent, and then chooses the spell's targets. */
        void chooseTargetsForOpponent(Player player, SpellAbility spell) {
            spell.getHostCard().setChosenPlayer(announcedOpponent);
            chooseTargets(player, spell);
        }

        /** Whether an opponent is chosen as the spell `sa` is cast, as "X is the number of cards in an opponent's graveyard" has. */
        /** Whether how many targets `sa` takes may depend on how often it was kicked. */
        static boolean countsKicks(SpellAbility sa) {
            return sa.isSpell() && sa.usesTargeting()
                    && sa.getHostCard().hasKeyword(forge.game.keyword.Keyword.MULTIKICKER);
        }

        static boolean announcesOpponent(SpellAbility sa) {
            return sa.isSpell() && "Opponent".equals(sa.getParam("AnnounceType"));
        }

        /**
         * How many times each cost with no keyword that "you may pay any number of times" is paid for
         * the spell about to be cast, by the variable Forge announces for it. Empty for any other.
         */
        final Map<String, String> announcedPayments = new LinkedHashMap<>();

        /** The number chosen for the spell about to be cast, or null when it asks for none. */
        Integer announcedNumber;

        /**
         * Settles how often each such cost of `sa` is paid, which Forge's AI never announces. Vellum
         * asks of each cost in the printed order and leaves out one that can't be paid even once, so
         * the answers name their costs only where each was asked about.
         */
        private void announcePayments(Player player, SpellAbility sa) {
            announcedPayments.clear();
            List<Integer> times = new ArrayList<>();
            for (JsonObject pick = takeFollowingFor(player, "repeated-cost"); pick != null;
                    pick = takeFollowingFor(player, "repeated-cost")) {
                times.add(pick.get("n").getAsInt());
            }
            if (times.isEmpty()) {
                return;
            }
            String[] variables = sa.getParamOrDefault("Announce", "").split(",");
            if (variables.length != times.size()) {
                throw new Unsupported("Vellum asked about " + times.size() + " of the "
                        + variables.length + " costs that may be paid any number of times");
            }
            for (int i = 0; i < variables.length; i++) {
                announcedPayments.put(variables[i].trim(), times.get(i).toString());
            }
            givePayments(sa);
        }

        /** Gives `sa` and its card, which is a new one once it is on the stack, what was announced. */
        void givePayments(SpellAbility sa) {
            announcedPayments.forEach((variable, times) -> {
                sa.setSVar(variable, times);
                sa.getHostCard().setSVar(variable, times);
            });
            if (announcedNumber != null) {
                sa.getHostCard().setChosenNumber(announcedNumber);
            }
        }

        /** Whether a creature type is chosen as `sa` is cast, for its targets or for its cost. */
        static boolean announcesCreatureType(SpellAbility sa) {
            return "CreatureType".equals(sa.getParam("AnnounceType")) || beholdsAType(sa);
        }

        /**
         * Whether a cost of `sa` is "choose a creature type and behold two creatures of that type".
         * Forge's AI works out what it beholds before it has chosen the type, so the type is settled
         * before the payment.
         */
        static boolean beholdsAType(SpellAbility sa) {
            return sa.getPayCosts() != null && sa.getPayCosts().hasSpecificCostType(CostChooseCreatureType.class);
        }

        /**
         * Settles the opponent whom the cost of `sa` counts something of, as "X is the number of
         * cards in an opponent's hand" does: the scripted one, or the only one.
         */
        private void announceOpponent(Player player, SpellAbility sa) {
            JsonObject scripted = takeFollowingFor(player, "choose-player");
            List<Player> opponents = List.copyOf(player.getOpponents());
            if (scripted == null && opponents.size() != 1) {
                throw new StepFailed("no opponent chosen for " + sa);
            }
            announcedOpponent = scripted == null ? opponents.get(0) : (Player) resolvePick(scripted, opponents);
            sa.getHostCard().setChosenPlayer(announcedOpponent);
        }

        /**
         * Settles the creature type of the targets of `sa` before those are chosen: the scripted
         * one, or the only one that `count` legal targets have, of which Vellum asks nothing.
         */
        void announceCreatureType(Player player, SpellAbility sa, int count) {
            announceScriptedType(player, sa, count);
            announcedType = sa.getHostCard().getChosenType();
        }

        private void announceScriptedType(Player player, SpellAbility sa, int count) {
            Card host = sa.getHostCard();
            JsonObject scripted = takeFollowingFor(player, "creature-type");
            if (scripted != null) {
                String type = scripted.get("name").getAsString();
                host.setChosenType(type.equals("Another creature type") ? "Kithkin" : type);
                return;
            }
            CostReveal behold = beholdsAType(sa) ? sa.getPayCosts().getCostPartByType(CostReveal.class) : null;
            int needed = behold == null ? count : behold.getAbilityAmount(sa);
            for (String type : CardType.getAllCreatureTypes()) {
                host.setChosenType(type);
                int found = behold == null ? candidates(sa).size()
                        : CardLists.getValidCards(player.getCardsIn(behold.getRevealFrom()),
                                behold.getType().split(";"), player, host, sa).size();
                if (found >= needed) {
                    return;
                }
            }
        }

        boolean scriptedModes(Player player, SpellAbility sa) {
            return sa.getApi() == ApiType.Charm && isAnswer(peekPastAsserts(), player, MODE_ANSWERS);
        }

        /** Mana the scripted modes add after Forge starts casting. */
        String modeMana(Player player, SpellAbility sa) {
            if (!scriptedModes(player, sa)) {
                return "";
            }
            StringBuilder mana = new StringBuilder();
            for (int i = next; i < steps.size(); i++) {
                JsonObject step = steps.get(i);
                if ("assert".equals(op(step))) {
                    continue;
                }
                if (!isAnswer(step, player, MODE_ANSWERS)) {
                    break;
                }
                JsonObject pick = step.getAsJsonObject("pick");
                if (pick.has("mode_mana")) {
                    mana.append(pick.get("mode_mana").getAsString());
                }
            }
            return mana.toString();
        }

        /** Chooses each targeted part's targets from the script's TargetCount and Target answers, or the only candidates. */
        void chooseTargets(Player player, SpellAbility sa) {
            chooseTargets(player, sa, null);
        }

        /** Chooses the targets of the parts of a spliced spell that its cast has not chosen yet. */
        void chooseUnchosenTargets(Player player, SpellAbility sa) {
            for (SpellAbility part = sa; part != null; part = part.getSubAbility()) {
                if (part.usesTargeting() && part.getTargets().isEmpty()) {
                    chooseTargets(player, part, null);
                }
            }
        }

        /**
         * The parts of `sa` in the order the card prints their targets. Forge puts "deals that much
         * damage to any target" before the prevention shield it follows on the card, and the shield
         * names its parent's target as the one dealt the damage.
         */
        static List<SpellAbility> partsAsPrinted(SpellAbility sa) {
            List<SpellAbility> parts = new ArrayList<>();
            for (SpellAbility part = sa; part != null; part = part.getSubAbility()) {
                boolean first = !parts.isEmpty() && "ParentTarget".equals(part.getParam("ShieldEffectTarget"));
                parts.add(first ? parts.size() - 1 : parts.size(), part);
            }
            return parts;
        }

        void chooseTargets(Player caster, SpellAbility sa, Integer divided) {
            for (SpellAbility part : partsAsPrinted(sa)) {
                if (!part.usesTargeting()) {
                    continue;
                }
                Player player = sa.isCopied() ? caster : partChooser(caster, part);
                // A copy keeps the original number of targets and the share at
                // each position, even if its controller chooses new recipients.
                boolean divides = part.isDividedAsYouChoose();
                List<Integer> shares = sa.isCopied() && divides
                        ? part.getTargets().stream().map(part::getDividedValue).toList() : List.of();
                part.resetTargets();
                TargetRestrictions tr = part.getTargetRestrictions();
                int min = tr.getMinTargets(part.getHostCard(), part);
                int max = tr.getMaxTargets(part.getHostCard(), part);
                List<GameObject> candidates = candidates(part);
                // Forge wants a target for a part it will skip, as Probe's "If Probe was kicked,
                // target player discards two cards" of an unkicked Probe, where Vellum asks for
                // none (CR 702.33g: "the spell's controller chooses those targets only if that
                // spell was kicked"). Any candidate will do: the part never resolves.
                // A part with up to Y targets, where Y is 0 unless it was kicked, takes none.
                if ("Kicked".equals(part.getParam("Condition")) && !sa.getRootAbility().isKicked()
                        && !candidates.isEmpty()) {
                    if (max > 0) {
                        part.getTargets().add(candidates.get(0));
                    }
                    continue;
                }
                if (min == 0 && candidates.isEmpty()) {
                    // "Up to one target Mount card" with none there: Vellum asks nothing of it, so
                    // the next count is for a later part.
                    continue;
                }
                JsonObject count = takeFollowing(player, Set.of("TargetCount"));
                // With X = 1, Vellum goes straight to the target. Forge allows zero targets
                // in its restriction, so the scripted target supplies the omitted count.
                if (count == null && divides && min == 0
                        && isAnswer(peekPastAsserts(), player, Set.of("Target"))) {
                    min = 1;
                }
                // "For each opponent, destroy target ...": Forge's script allows none, where
                // Vellum requires one of each player who has one, and so asks no count.
                if (count == null && min == 0 && part.hasParam("TargetsForEachPlayer")
                        && isAnswer(peekPastAsserts(), player, Set.of("Target"))) {
                    min = (int) candidates.stream().filter(Card.class::isInstance)
                            .map(candidate -> ((Card) candidate).getController()).distinct().count();
                }
                int wanted = shares.isEmpty() ? (count != null ? count.get("n").getAsInt() : min)
                        : shares.size();
                List<GameObject> chosen = new ArrayList<>();
                for (int i = 0; i < wanted; i++) {
                    JsonObject randomPick = takeFollowing(player, Set.of("RandomTarget"));
                    JsonObject pick = takeFollowing(player, Set.of("Target"));
                    GameObject target;
                    if (randomPick != null) {
                        if (!tr.isRandomTarget() || pick != null) {
                            throw new StepFailed("Forge does not draw a random target for " + part);
                        }
                        target = randomPick.has("object") ? snapshotObject(randomPick.getAsJsonObject("object"))
                                : player(randomPick);
                        if (!candidates.contains(target)) {
                            throw new StepFailed("random target " + target + " is not among " + candidates);
                        }
                    } else if (pick != null) {
                        target = resolvePick(pick, candidates);
                    } else if (!candidates.isEmpty() && next >= steps.size()) {
                        // The scenario ends with this target still to be chosen, and compares
                        // nothing after it.
                        target = candidates.get(0);
                    } else if (candidates.size() == 1 || (max == 1 && wanted == 1 && sameName(candidates))) {
                        // Vellum asks nothing of one candidate, or of interchangeable ones.
                        target = candidates.get(0);
                    } else {
                        throw new StepFailed("unscripted target for " + part + " among " + candidates);
                    }
                    candidates.remove(target);
                    part.getTargets().add(target);
                    chosen.add(target);
                    // "For each player, ... up to one target ... that player controls", and "for each
                    // graveyard ..., target card from that graveyard".
                    if ((part.hasParam("TargetsForEachPlayer")
                            || part.hasParam("TargetsWithDifferentControllers"))
                            && target instanceof Card taken) {
                        candidates.removeIf(other -> other instanceof Card card
                                && card.getController() == taken.getController());
                    }
                }
                if (!shares.isEmpty()) {
                    for (int i = 0; i < chosen.size(); i++) {
                        part.addDividedAllocation(chosen.get(i), shares.get(i));
                    }
                } else if (divides && !chosen.isEmpty()) {
                    int total = divided != null ? divided : AbilityUtils.calculateAmount(
                            part.getHostCard(), part.getParam("DividedAsYouChoose"), part);
                    int remaining = total;
                    for (int i = 0; i < chosen.size(); i++) {
                        int others = chosen.size() - 1 - i;
                        int share;
                        if (others == 0) {
                            share = remaining;
                        } else if (remaining == others + 1) {
                            share = 1;
                        } else {
                            JsonObject pick = takeFollowing(player, Set.of("DivideDamage", "DistributeCounters"));
                            if (pick == null) {
                                throw new StepFailed("unscripted divided damage share for " + part);
                            }
                            share = pick.get("n").getAsInt();
                        }
                        remaining -= share;
                        part.addDividedAllocation(chosen.get(i), share);
                    }
                }
            }
        }

        /**
         * Who chooses the targets of one part: `caster`, unless the part names another player, as
         * "target creature of an opponent's choice" does. Where several opponents could be that
         * player, Vellum asks the caster which one it is just before the target. The part keeps the
         * player, because "they control" is read from it.
         */
        Player partChooser(Player caster, SpellAbility part) {
            if (!part.hasParam("TargetingPlayer")) {
                return caster;
            }
            PlayerCollection players = AbilityUtils.getDefinedPlayers(
                    part.getHostCard(), part.getParam("TargetingPlayer"), part);
            if (players.size() == 1) {
                part.setTargetingPlayer(players.get(0));
                return players.get(0);
            }
            if (next < steps.size() && isAnswer(steps.get(next), caster, Set.of("ChooseObject"))
                    && steps.get(next).getAsJsonObject("pick").has("player")) {
                int named = steps.get(next).getAsJsonObject("pick").get("player").getAsInt();
                for (Player each : players) {
                    if (seat(each) == named) {
                        next++;
                        part.setTargetingPlayer(each);
                        return each;
                    }
                }
            }
            return caster;
        }

        static boolean sameName(List<GameObject> objects) {
            if (objects.isEmpty()) {
                return false;
            }
            String first = null;
            for (GameObject object : objects) {
                if (!(object instanceof Card card)) {
                    return false;
                }
                if (first == null) {
                    first = card.getName();
                } else if (!first.equals(card.getName())) {
                    return false;
                }
            }
            return true;
        }

        GameObject resolvePick(JsonObject pick, List<? extends GameObject> options) {
            String kind = pick.get("pick").getAsString();
            for (GameObject option : options) {
                switch (kind) {
                    case "Card" -> {
                        String name = pick.get("card").getAsString();
                        if (option instanceof Card card && named(card, name)) {
                            return option;
                        }
                        if (option instanceof SpellAbility spell) {
                            // "Whenever ... this turn": Forge gives the ability to an effect object
                            // that the spell made, where Vellum names the spell's card.
                            Card host = spell.getHostCard();
                            Card maker = host.isImmutable() ? host.getEffectSource() : null;
                            if (named(host, name) || maker != null && named(maker, name)) {
                                return option;
                            }
                        }
                    }
                    case "Player" -> {
                        if (option instanceof Player p && seat(p) == pick.get("player").getAsInt()) {
                            return option;
                        }
                    }
                    case "DefendingPlayer" -> {
                        // A created attacker can choose the defending player or their planeswalker.
                        if (option instanceof Player) {
                            return option;
                        }
                    }
                    default -> throw new StepFailed("a " + kind + " pick where Forge wants one of " + options);
                }
            }
            if (paymentDoubt != null && options.isEmpty()) {
                throw new Unsupported("Forge's AI could not make " + paymentDoubt);
            }
            throw new StepFailed("no " + pick + " among " + options);
        }

        // ---- Asserts ----

        /** Whether `card` goes by `name` in a scenario: its own name, or for a face-down card, which has none (CR 708.2a), or one whose name an effect set (CR 612.8), its card's. A Room goes by both names of its card, whichever doors are unlocked (CR 709.5). */
        static boolean named(Card card, String name) {
            // A script calls a face-down permanent by its card's name, and only a face-up copy of one
            // has no name.
            return (card.getName().equals(name) && !(name.isEmpty() && card.isFaceDown()))
                    // Forge names some predefined tokens without the word: "Heartwood".
                    || (card.isToken() && (card.getName() + " Token").equals(name))
                    || (card.hasNameOverwrite() && card.getCurrentState().getName().equals(name))
                    || (card.isFaceDown() && card.getState(CardStateName.Original).getName().equals(name))
                    || (card.isRoom() && name.equals(card.getState(CardStateName.LeftSplit).getName()
                        + " // " + card.getState(CardStateName.RightSplit).getName()))
                    || (card.isSplitCard() && card.getCurrentStateName() == CardStateName.Original
                        && card.getState(CardStateName.LeftSplit).getName().equals(name));
        }

        List<Card> controlled(Player player, String name) {
            List<Card> result = new ArrayList<>();
            for (Card card : player.getCardsIn(ZoneType.Battlefield)) {
                if (named(card, name)) {
                    result.add(card);
                }
            }
            return result;
        }

        Card first(Player player, String name, Boolean token) {
            for (Card card : controlled(player, name)) {
                if (token == null || card.isToken() == token) {
                    return card;
                }
            }
            throw new StepFailed("p" + seat(player) + " controls no " + (Boolean.TRUE.equals(token) ? "token " : "") + name);
        }

        /** The first object named `name` in `zone`: a permanent `player` controls, a spell they control, or a card they own elsewhere. */
        Card in(Player player, String zone, String name) {
            ZoneType type = ZoneType.valueOf(zone);
            if (type == ZoneType.Battlefield) {
                return first(player, name, null);
            }
            for (Card card : game.getCardsIn(type)) {
                Player who = type == ZoneType.Stack ? card.getController() : card.getOwner();
                if (who == player && named(card, name)) {
                    return card;
                }
            }
            throw new StepFailed("p" + seat(player) + " has no " + name + " in " + zone);
        }

        /** A card's colors by name, white first. */
        static List<String> colorNames(Card card) {
            forge.card.ColorSet set = card.getColor();
            List<String> names = new ArrayList<>();
            if (set.hasWhite()) {
                names.add("White");
            }
            if (set.hasBlue()) {
                names.add("Blue");
            }
            if (set.hasBlack()) {
                names.add("Black");
            }
            if (set.hasRed()) {
                names.add("Red");
            }
            if (set.hasGreen()) {
                names.add("Green");
            }
            return names;
        }

        Card snapshotObject(JsonObject ref) {
            Player player = player(ref);
            ZoneType zone = ZoneType.valueOf(ref.get("zone").getAsString());
            String name = ref.get("name").isJsonNull() ? null : ref.get("name").getAsString();
            int left = ref.get("index").getAsInt();
            for (Card card : player.getCardsIn(zone)) {
                // A face-down card and a Room with both doors locked have no name (CR 708.2a, 709.5).
                boolean matches = name == null
                        ? card.isFaceDown() || card.getName().isEmpty()
                        : !card.isFaceDown() && named(card, name);
                if (matches && left-- == 0) {
                    return card;
                }
            }
            List<String> found = new ArrayList<>();
            for (Card card : player.getCardsIn(zone)) {
                found.add("'" + card.getName() + "' (face down: " + card.isFaceDown()
                        + ", token: " + card.isToken() + ")");
            }
            throw new StepFailed("no object at " + ref + " among " + found);
        }

        // Forge models basic landwalk as a parameterized keyword. The remaining entries
        // use its keyword enum. Mana abilities do not appear in either list.
        static final Map<String, String> SNAPSHOT_LANDWALK = Map.of(
                "PLAINSWALK", "Landwalk:Plains", "ISLANDWALK", "Landwalk:Island",
                "SWAMPWALK", "Landwalk:Swamp", "MOUNTAINWALK", "Landwalk:Mountain",
                "FORESTWALK", "Landwalk:Forest");
        static final Set<Keyword> SNAPSHOT_KEYWORDS = Set.of(
                Keyword.BANDING, Keyword.MENACE, Keyword.FIRST_STRIKE, Keyword.DOUBLE_STRIKE, Keyword.FLYING, Keyword.REACH,
                Keyword.VIGILANCE,
                Keyword.FLASH, Keyword.HASTE, Keyword.DELVE, Keyword.CONVOKE, Keyword.IMPROVISE, Keyword.TRAMPLE,
                Keyword.LIFELINK,
                Keyword.DEATHTOUCH, Keyword.INDESTRUCTIBLE, Keyword.SHROUD, Keyword.CHANGELING, Keyword.DEVOID,
                Keyword.SHADOW, Keyword.ASCEND, Keyword.STORIED, Keyword.FLANKING, Keyword.DEFENDER, Keyword.FEAR,
                Keyword.INTIMIDATE, Keyword.SKULK, Keyword.HORSEMANSHIP, Keyword.INFECT,
                Keyword.WITHER, Keyword.DECAYED, Keyword.READ_AHEAD, Keyword.SPACE_SCULPTOR,
                Keyword.PHASING);

        static List<String> strings(JsonArray values) {
            List<String> result = new ArrayList<>();
            for (JsonElement value : values) {
                result.add(value.getAsString());
            }
            return result;
        }

        static void snapshotEquals(String field, Object expected, Object actual) {
            if (!expected.equals(actual)) {
                throw new StepFailed(field + ": expected " + expected + ", Forge has " + actual);
            }
        }

        static void checkCardCharacteristics(Card card, JsonObject state) {
            snapshotEquals("colors", strings(state.getAsJsonArray("colors")), colorNames(card));
            var type = card.getType();
            snapshotEquals("types", Set.copyOf(strings(state.getAsJsonArray("types"))),
                    type.getCoreTypes().stream().map(t -> t.name().toUpperCase(java.util.Locale.ROOT))
                            .collect(Collectors.toSet()));
            boolean allCreatureTypes = state.get("all_creature_types").getAsBoolean();
            snapshotEquals("has every creature type", allCreatureTypes, type.hasAllCreatureTypes());
            boolean allNonbasicLandTypes = state.has("all_nonbasic_land_types")
                    && state.get("all_nonbasic_land_types").getAsBoolean();
            if (allNonbasicLandTypes) {
                snapshotEquals("has every nonbasic land type", true,
                        type.hasSubtype("Gate") && type.hasSubtype("Urza's") && type.hasSubtype("Power-Plant"));
            }
            Set<String> expectedSubtypes = Set.copyOf(strings(state.getAsJsonArray("subtypes")));
            snapshotEquals("subtypes", expectedSubtypes,
                    type.getSubtypes().stream()
                            .filter(subtype -> !allCreatureTypes || !forge.card.CardType.isACreatureType(subtype))
                            .filter(subtype -> !allNonbasicLandTypes
                                    || !forge.card.CardType.isALandType(subtype)
                                    || forge.card.CardType.isABasicLandType(subtype))
                            // "Kithkin" is this harness's stand-in for Vellum's "Another creature type",
                            // which has no bit in Vellum's game subtype set.
                            .filter(subtype -> expectedSubtypes.contains("Kithkin") || !subtype.equals("Kithkin"))
                            .collect(Collectors.toSet()));
        }

        void checkPermanentState(JsonObject assertion) {
            Card card = snapshotObject(assertion.getAsJsonObject("object"));
            JsonObject state = assertion.getAsJsonObject("state");
            checkCardCharacteristics(card, state);
            Set<String> keywords = SNAPSHOT_KEYWORDS.stream().filter(card::hasKeyword)
                    .map(Enum::name).collect(Collectors.toSet());
            SNAPSHOT_LANDWALK.forEach((keyword, script) -> {
                if (card.hasKeyword(script)) {
                    keywords.add(keyword);
                }
            });
            // Forge writes trample over planeswalkers as a parameter of trample.
            keywords.remove("TRAMPLE");
            for (var trample : card.getKeywords(Keyword.TRAMPLE)) {
                keywords.add(trample.getOriginal().equals("Trample:Planeswalker")
                        ? "TRAMPLE_OVER_PLANESWALKERS" : "TRAMPLE");
            }
            for (var hexproof : card.getKeywords(Keyword.HEXPROOF)) {
                String original = hexproof.getOriginal();
                if (original.equals("Hexproof")) {
                    keywords.add("HEXPROOF");
                    continue;
                }
                if (original.startsWith("Hexproof:Card.MonoColor")) {
                    keywords.add("HEXPROOF_FROM_MONOCOLORED");
                    continue;
                }
                if (original.startsWith("Hexproof:Card.MultiColor")) {
                    keywords.add("HEXPROOF_FROM_MULTICOLORED");
                    continue;
                }
                if (original.startsWith("Hexproof:Instant")) {
                    keywords.add("HEXPROOF_FROM_INSTANTS");
                    continue;
                }
                if (original.startsWith("Hexproof:Planeswalker")) {
                    keywords.add("HEXPROOF_FROM_PLANESWALKERS");
                    continue;
                }
                if (original.startsWith("Hexproof:Artifact")) {
                    keywords.add("HEXPROOF_FROM_ARTIFACTS");
                    continue;
                }
                if (original.startsWith("Hexproof:Creature")) {
                    keywords.add("HEXPROOF_FROM_CREATURES");
                    continue;
                }
                if (original.startsWith("Hexproof:Enchantment")) {
                    keywords.add("HEXPROOF_FROM_ENCHANTMENTS");
                    continue;
                }
                // Forge scripts "from activated and triggered abilities" as one keyword for each.
                if (original.startsWith("Hexproof:Activated")
                        || original.startsWith("Hexproof:Triggered")) {
                    keywords.add("HEXPROOF_FROM_ABILITIES");
                    continue;
                }
                // Forge scripts "from each color" as one keyword, and Vellum has one per color.
                if (original.startsWith("Hexproof:Card.nonColorless")) {
                    for (String color : List.of("WHITE", "BLUE", "BLACK", "RED", "GREEN")) {
                        keywords.add("HEXPROOF_FROM_" + color);
                    }
                    continue;
                }
                for (String color : List.of("White", "Blue", "Black", "Red", "Green")) {
                    if (original.equals("Hexproof:" + color)) {
                        keywords.add("HEXPROOF_FROM_" + color.toUpperCase(java.util.Locale.ROOT));
                    }
                }
            }
            snapshotEquals("keywords", Set.copyOf(strings(state.getAsJsonArray("keywords"))), keywords);
            snapshotEquals("damage marked", state.get("damage").getAsInt(), card.getDamage());
            GameEntity host = null;
            if (!state.get("attached_to").isJsonNull()) {
                host = snapshotObject(state.getAsJsonObject("attached_to"));
            } else if (state.has("enchanted_player")) {
                host = game.getRegisteredPlayers().get(state.get("enchanted_player").getAsInt());
            }
            if (!java.util.Objects.equals(host, card.getEntityAttachedTo())) {
                throw new StepFailed("attached to " + card.getEntityAttachedTo() + ", expected " + host);
            }
            checkPowerToughness(card, state);
        }

        static void checkPowerToughness(Card card, JsonObject state) {
            if (!state.get("pt").isJsonNull()) {
                JsonArray pt = state.getAsJsonArray("pt");
                snapshotEquals("power", pt.get(0).getAsInt(), card.getNetPower());
                snapshotEquals("toughness", pt.get(1).getAsInt(), card.getNetToughness());
            }
        }

        SpellAbilityStackInstance stackAt(int depth) {
            int left = depth;
            for (SpellAbilityStackInstance item : game.getStack()) {
                if (left-- == 0) {
                    return item;
                }
            }
            throw new StepFailed("empty stack at depth " + depth);
        }

        void checkStackObject(JsonObject assertion) {
            SpellAbilityStackInstance item = stackAt(assertion.get("depth").getAsInt());
            snapshotEquals("is a spell", assertion.get("spell").getAsBoolean(), item.isSpell());
            snapshotEquals("stack controller", assertion.get("controller").getAsInt(), seat(item.getActivatingPlayer()));
            String expected = assertion.get("name").getAsString();
            Card source = item.getSourceCard();
            // An ability that waits for the rest of the turn is on a stand-in card that Forge
            // names "Electric Seaweed (1)'s Effect", after the permanent that made it.
            if (!expected.equals(source.getName()) && source.isImmutable() && source.getEffectSource() != null) {
                source = source.getEffectSource();
            }
            snapshotEquals("stack name", expected, source.getName());
        }

        void checkSpellState(JsonObject assertion) {
            SpellAbilityStackInstance item = stackAt(assertion.get("depth").getAsInt());
            snapshotEquals("is a spell", true, item.isSpell());
            // The ability's host is the card as cast (CR 716.3b): "While on the stack as
            // an Adventure, the spell has only its alternative characteristics."
            Card spell = item.getSpellAbility().getHostCard();
            JsonObject state = assertion.getAsJsonObject("state");
            checkCardCharacteristics(spell, state);
            snapshotEquals("mana value", state.get("mana_value").getAsInt(), spell.getCMC());
            checkPowerToughness(spell, state);
        }

        /**
         * Whether the mana that `part` makes remembers what it may be spent on, or what it does to
         * the spell it is spent on (CR 106.6): a keyword it gives, or an ability it triggers.
         */
        static boolean remembers(forge.game.spellability.AbilityManaPart part) {
            return !part.getManaRestrictions().isEmpty() || part.getKeywords() != null
                    || part.getTriggersWhenSpent() || part.isCannotCounterPaidWith() || part.addsCounters(null);
        }

        void checkManaPool(JsonObject assertion) {
            byte[] colors = forge.card.mana.ManaAtom.MANATYPES;
            JsonArray amounts = assertion.getAsJsonArray("amounts");
            for (int i = 0; i < colors.length; i++) {
                snapshotEquals("mana pool: " + colors[i], amounts.get(i).getAsInt(),
                        player(assertion).getManaPool().getAmountOfColor(colors[i]));
            }
        }

        /** Set while `canPayOnStack` asks whether creatures or artifacts could pay for a cast. */
        boolean probingCast;

        /**
         * Whether `caster` could pay for `sa` with the convoke or improvise that a permanent gives
         * the spell once it is on the stack ("Artifact spells you cast have convoke", Chief
         * Engineer). A player announces a spell, which puts it on the stack, before paying for it
         * (CR 601.2a, 601.2h), but Forge gives the keyword only there, so a card still in hand
         * lacks it. `proposed` is the card's copy that has been given the zone it is cast from.
         */
        boolean canPayOnStack(SpellAbility sa, Card proposed, Player caster) {
            boolean given = false;
            for (Card source : game.getCardsIn(ZoneType.Battlefield)) {
                for (var ability : source.getStaticAbilities()) {
                    if (!ability.checkConditions(StaticAbilityMode.Continuous)
                            || !ability.hasParam("AddKeyword") || !ability.hasParam("Affected")
                            || !ZoneType.listValueOf(ability.getParamOrDefault("AffectedZone", "Battlefield"))
                                    .contains(ZoneType.Stack)
                            || !ability.matchesValidParam("Affected", proposed)) {
                        continue;
                    }
                    for (String keyword : ability.getParam("AddKeyword").split(" & ")) {
                        if (keyword.equals("Convoke") || keyword.equals("Improvise")) {
                            proposed.addIntrinsicKeyword(keyword);
                            given = true;
                        }
                    }
                }
            }
            if (!given) {
                return false;
            }
            probingCast = true;
            try {
                return ComputerUtilCost.canPayCost(sa.copy(proposed, caster, true), caster, false);
            } finally {
                probingCast = false;
            }
        }

        void check(JsonObject step) {
            JsonObject a = step.getAsJsonObject("assertion");
            String kind = a.get("assert").getAsString();
            Object expected;
            Object actual;
            try {
                switch (kind) {
                    case "Life" -> {
                        expected = a.get("life").getAsInt();
                        actual = player(a).getLife();
                    }
                    case "Designation" -> {
                        expected = a.get("held").getAsBoolean();
                        Player holder = player(a);
                        actual = switch (a.get("designation").getAsString()) {
                            case "Monarch" -> holder.isMonarch();
                            case "Initiative" -> holder.hasInitiative();
                            case "CitysBlessing" -> holder.hasBlessing();
                            case "EnduringStory" -> holder.hasEnduringStory();
                            default -> throw new IllegalArgumentException("unknown designation " + a);
                        };
                    }
                    case "Speed" -> {
                        expected = a.get("speed").getAsInt();
                        actual = player(a).getSpeed();
                    }
                    case "RingLevel" -> {
                        expected = a.get("level").getAsInt();
                        actual = Math.min(4, player(a).getNumRingTemptedYou());
                    }
                    case "RingBearer" -> {
                        expected = a.get("card").isJsonNull() ? "none" : a.get("card").getAsString();
                        Card bearer = player(a).getRingBearer();
                        actual = bearer == null || !bearer.isInPlay() ? "none" : bearer.getName();
                    }
                    case "DayNight" -> {
                        expected = a.get("time").getAsString();
                        actual = game.isDay() ? "day" : game.isNight() ? "night" : "neither";
                    }
                    case "CastAvailable" -> {
                        expected = a.get("available").getAsBoolean();
                        ZoneType zone = ZoneType.valueOf(a.get("zone").getAsString());
                        String name = a.get("card").getAsString();
                        Player caster = player(a);
                        boolean offered = false;
                        for (Card card : game.getCardsIn(zone)) {
                            if (!named(card, name)) {
                                continue;
                            }
                            if (card.getAllPossibleAbilities(caster, true).stream()
                                    .anyMatch(sa -> sa.isSpell() && sa.canPlay()
                                            && sa.checkRestrictions(proposed(sa, card), caster)
                                            && (ComputerUtilCost.canPayCost(sa, caster, false)
                                                    || canPayOnStack(sa, proposed(sa, card), caster))
                                            && hasTargets(sa))) {
                                offered = true;
                                break;
                            }
                        }
                        actual = offered;
                    }
                    case "ActivationAvailable" -> {
                        expected = a.get("available").getAsBoolean();
                        Player activator = player(a);
                        boolean offered = false;
                        String activated = a.get("card").getAsString();
                        List<Card> sources = controlled(activator, activated);
                        for (Card card : activator.getCardsIn(List.of(ZoneType.Hand, ZoneType.Graveyard))) {
                            if (named(card, activated)) {
                                sources.add(card);
                            }
                        }
                        // Another player's exiled card too: checkRestrictions says who may.
                        for (Card card : activator.getGame().getCardsIn(ZoneType.Exile)) {
                            if (named(card, activated)) {
                                sources.add(card);
                            }
                        }
                        for (Card card : sources) {
                            // Forge asks what stops an activation (CR 602.5) apart from canPlay.
                            if (card.getAllPossibleAbilities(activator, true).stream()
                                    .anyMatch(sa -> sa.isActivatedAbility() && !sa.isManaAbility()
                                            && sa.canPlay()
                                            && sa.checkRestrictions(card, activator)
                                            && ComputerUtilCost.canPayCost(sa, activator, false)
                                            && hasTargets(sa))) {
                                offered = true;
                                break;
                            }
                        }
                        actual = offered;
                    }
                    case "Count" -> {
                        expected = a.get("count").getAsInt();
                        ZoneType zone = ZoneType.valueOf(a.get("zone").getAsString());
                        String name = a.get("card").isJsonNull() ? null : a.get("card").getAsString();
                        int count = 0;
                        for (Card card : game.getCardsIn(zone)) {
                            if (card.getOwner() == player(a) && (name == null || named(card, name))) {
                                count++;
                            }
                        }
                        // CR 718.6a: the junkyard is a pile in the command zone, not a zone.
                        if (zone == ZoneType.Command) {
                            for (Card card : player(a).getCardsIn(ZoneType.Junkyard)) {
                                if (named(card, name)) {
                                    count++;
                                }
                            }
                        }
                        actual = count;
                    }
                    case "CommanderDamage" -> {
                        // CR 903.10a: the combat damage `victim` has been dealt by the
                        // commander of the seat `commander`.
                        expected = a.get("damage").getAsInt();
                        Player victim = game.getRegisteredPlayers().get(a.get("victim").getAsInt());
                        actual = victim.getCommanderDamage(commanderOf(a.get("commander").getAsInt()));
                    }
                    case "Tapped" -> {
                        expected = a.get("count").getAsInt();
                        int count = 0;
                        for (Card card : controlled(player(a), a.get("card").getAsString())) {
                            if (card.isTapped()) {
                                count++;
                            }
                        }
                        actual = count;
                    }
                    case "TappedMana" -> {
                        // A tapped attacker can have a mana ability that works only in hand.
                        // Check the zone alone since a tapped source may no longer pay its cost.
                        expected = a.get("count").getAsInt();
                        int count = 0;
                        for (Card card : player(a).getCardsIn(ZoneType.Battlefield)) {
                            if (card.isTapped() && card.getManaAbilities().stream()
                                    .anyMatch(sa -> sa.getRestrictions().checkZoneRestrictions(card, sa))) {
                                count++;
                            }
                        }
                        actual = count;
                    }
                    case "Controls" -> {
                        expected = a.get("count").getAsInt();
                        actual = controlled(player(a), a.get("card").getAsString()).size();
                    }
                    case "FaceDown" -> {
                        expected = a.get("count").getAsInt();
                        int count = 0;
                        for (Card card : controlled(player(a), a.get("card").getAsString())) {
                            if (card.isFaceDown()) {
                                count++;
                            }
                        }
                        actual = count;
                    }
                    case "Attacking" -> {
                        expected = a.get("count").getAsInt();
                        Combat combat = game.getCombat();
                        int count = 0;
                        for (Card card : controlled(player(a), a.get("card").getAsString())) {
                            if (combat != null && combat.isAttacking(card)) {
                                count++;
                            }
                        }
                        actual = count;
                    }
                    case "Pt" -> {
                        Card card = first(player(a), a.get("card").getAsString(), a.get("token").getAsBoolean());
                        expected = a.get("power").getAsInt() + "/" + a.get("toughness").getAsInt();
                        actual = card.getNetPower() + "/" + card.getNetToughness();
                    }
                    case "Creature" -> {
                        expected = a.get("creature").getAsBoolean();
                        actual = first(player(a), a.get("card").getAsString(), null).isCreature();
                    }
                    case "Monstrous" -> {
                        expected = a.get("monstrous").getAsBoolean();
                        actual = first(player(a), a.get("card").getAsString(), null).isMonstrous();
                    }
                    case "Subtype" -> {
                        expected = a.get("has").getAsBoolean();
                        first(player(a), a.get("card").getAsString(), null);
                        actual = false;
                        for (Card card : controlled(player(a), a.get("card").getAsString())) {
                            actual = (Boolean) actual || card.getType().hasSubtype(a.get("subtype").getAsString());
                        }
                    }
                    case "Counters" -> {
                        expected = a.get("count").getAsInt();
                        CounterType type = CounterType.getType(a.get("kind").getAsString());
                        actual = first(player(a), a.get("card").getAsString(), null).getCounters(type);
                    }
                    case "PlayerCounters" -> {
                        expected = a.get("count").getAsLong();
                        CounterType type = CounterEnumType.valueOf(a.get("kind").getAsString());
                        actual = (long) player(a).getCounters(type);
                    }
                    case "Colors" -> {
                        List<String> colors = new ArrayList<>();
                        for (JsonElement color : a.getAsJsonArray("colors")) {
                            colors.add(color.getAsString());
                        }
                        expected = colors;
                        actual = colorNames(in(player(a), a.get("zone").getAsString(), a.get("card").getAsString()));
                    }
                    case "PtIn" -> {
                        Card card = in(player(a), a.get("zone").getAsString(), a.get("card").getAsString());
                        expected = a.get("power").getAsInt() + "/" + a.get("toughness").getAsInt();
                        actual = card.getNetPower() + "/" + card.getNetToughness();
                    }
                    case "ManaValue" -> {
                        Card permanent = snapshotObject(a.getAsJsonObject("object"));
                        expected = a.get("value").getAsInt();
                        actual = permanent.getCMC();
                    }
                    case "PermanentState" -> {
                        checkPermanentState(a);
                        return;
                    }
                    case "SpellState" -> {
                        checkSpellState(a);
                        return;
                    }
                    case "StackObject" -> {
                        checkStackObject(a);
                        return;
                    }
                    case "ManaPool" -> {
                        checkManaPool(a);
                        return;
                    }
                    case "Stack" -> {
                        expected = a.get("count").getAsInt();
                        actual = game.getStack().size();
                    }
                    case "Library" -> {
                        List<String> top = new ArrayList<>();
                        for (JsonElement name : a.getAsJsonArray("top")) {
                            top.add(name.getAsString());
                        }
                        expected = top;
                        List<String> names = new ArrayList<>();
                        CardCollectionView library = player(a).getCardsIn(ZoneType.Library);
                        for (int i = 0; i < Math.min(top.size(), library.size()); i++) {
                            names.add(library.get(i).getName());
                        }
                        actual = names;
                    }
                    case "Mana" -> {
                        expected = a.get("amount").getAsInt();
                        byte color = (byte) forge.card.mana.ManaAtom.class.getField(a.get("color").getAsString()).getInt(null);
                        actual = player(a).getManaPool().getAmountOfColor(color);
                    }
                    case "TeamWon" -> {
                        // CR 104.2c: each player on the winning team wins the game. Forge names a
                        // winning team only when two of its players survive, so compare with the
                        // team of the player it says won.
                        expected = "true";
                        int team = game.getRegisteredPlayers().get(a.get("player").getAsInt()).getTeam();
                        boolean won = false;
                        for (Player other : game.getRegisteredPlayers()) {
                            boolean together = other == game.getRegisteredPlayers().get(a.get("player").getAsInt())
                                    || (team >= 0 && other.getTeam() == team);
                            won |= together && game.isGameOver()
                                    && game.getOutcome().isWinner(other.getLobbyPlayer());
                        }
                        actual = String.valueOf(won);
                    }
                    case "Outcome" -> {
                        JsonObject outcome = a.getAsJsonObject("outcome");
                        expected = outcome.toString();
                        JsonObject now = new JsonObject();
                        if (!game.isGameOver()) {
                            now.addProperty("ending", "InProgress");
                        } else if (game.getOutcome().isDraw()) {
                            now.addProperty("ending", "Draw");
                        } else {
                            now.addProperty("ending", "Win");
                            now.addProperty("player", seat(game.getOutcome().getWinningPlayer().getPlayer() == null
                                    ? null : winner()));
                        }
                        actual = now.toString();
                    }
                    default -> {
                        recordFailure("script", "step " + (next - 1) + " " + a + ": unknown assert " + kind);
                        return;
                    }
                }
            } catch (StepFailed e) {
                recordFailure("disagreement", "step " + (next - 1) + " " + a + ": " + e.getMessage());
                return;
            } catch (ReflectiveOperationException e) {
                throw new StepFailed("bad mana color in " + a);
            }
            if (!expected.equals(actual)) {
                recordFailure("disagreement", "step " + (next - 1) + " " + a + ": Forge has " + actual + " at " + where());
            }
        }

        Player winner() {
            for (Player p : game.getRegisteredPlayers()) {
                if (!p.hasLost()) {
                    return p;
                }
            }
            return null;
        }

        String where() {
            PhaseHandler phases = game.getPhaseHandler();
            return "turn " + phases.getTurn() + " " + phases.getPhase() + ", stack " + game.getStack().size();
        }

        static JsonArray strings(List<String> values) {
            JsonArray array = new JsonArray();
            values.forEach(array::add);
            return array;
        }

        static String stackTrace(Throwable t) {
            java.io.StringWriter writer = new java.io.StringWriter();
            t.printStackTrace(new java.io.PrintWriter(writer));
            String text = writer.toString();
            return text.length() > 4000 ? text.substring(0, 4000) : text;
        }
    }

    static final class ScriptedLobbyPlayer extends LobbyPlayerAi {
        private final Run run;

        ScriptedLobbyPlayer(String name, Run run) {
            super(name, null);
            this.run = run;
        }

        @Override
        public Player createIngamePlayer(Game game, int id) {
            Player player = new Player(getName(), game, id);
            player.setFirstController(new ScriptedController(game, player, this, run));
            return player;
        }

        @Override
        public PlayerController createMindSlaveController(Player master, Player slave) {
            return new ScriptedController(slave.getGame(), slave, this, run);
        }
    }

    /** The AI's controller, with the script's answers where it has them. */
    static final class ScriptedController extends PlayerControllerAi {
        private static final Set<String> YES_NO = Set.of("YesNo");
        private static final Set<String> KEEP_BY_TYPE = Set.of("KeepByType");
        private static final Set<String> TAKE_BY_TYPE = Set.of("TakeByType");
        private static final Set<String> CHOOSE_PILE = Set.of("ChoosePile");
        private static final Set<String> DAMAGE_DIVISION = Set.of("DamageDivision");
        /** The colors by Vellum's number for each, as Forge names them in lower case. */
        private static final String[] COLORS = {"white", "blue", "black", "red", "green"};
        /** The name chosen for Vellum's "another card": a real card that no scenario uses. */
        private static final String ANOTHER_CARD = "Black Lotus";
        /**
         * The words a text change chooses among (purposes "replace-word" and "new-word"), in the
         * order Vellum numbers them: the five colors, then the five basic land types.
         */
        private static final String[] WORDS = {
            "white", "blue", "black", "red", "green", "Plains", "Island", "Swamp", "Mountain", "Forest"
        };
        private static final Set<String> OBJECTS = Set.of("ChooseObject", "ChooseUpTo", "Target", "AttackTarget", "CastOffer");
        private static final Set<String> OPTIONAL_OBJECTS = Set.of("ChooseObject", "ChooseUpTo", "Target", "AttackTarget", "CastOffer", "YesNo");

        private final Run run;
        // What the script picked since this player's last priority, in its order.
        private final List<Object> lastPicks = new ArrayList<>();
        // A graveyard selection that Forge asks for as a count followed by that many cards.
        private List<Card> countedGraveyardPicks = List.of();
        // The answer to a cast offer that chose the card Forge is about to cast.
        private JsonObject offered;
        // Whether the last `pickMany` ended because the script had no further answer, not Done.
        private boolean scriptRanOut;
        // The purpose of the last answer `pickMany` took, for the confirmation Forge asks after it.
        private String lastPurpose;
        // The turn in which this player refused to pay for the blocks another player chose, or 0.
        private int refusedCombatCosts;
        // The permanents Vellum's answers to its untap step's "keep-tapped" question keep
        // tapped, by name, and the turn whose untap step they answer.
        private List<String> keptTapped = new ArrayList<>();
        private int keptTappedTurn = -1;

        ScriptedController(Game game, Player player, LobbyPlayerAi lobby, Run run) {
            super(game, player, lobby);
            this.run = run;
        }

        @Override
        public List<SpellAbility> chooseSpellAbilityToPlay() {
            lastPicks.clear();
            return run.priority(player);
        }

        /**
         * Names the kind of counter that a cost such as "Remove two counters from this creature"
         * takes. Forge's AI declines to give up a useful counter for such a cost, so where the source has counters of
         * one kind only, the cost is paid with that kind.
         */
        private void nameRemovedCounters(SpellAbility sa) {
            if (sa.getPayCosts() == null) {
                return;
            }
            java.util.Set<CounterType> kinds = sa.getHostCard().getCounters().elementSet();
            if (kinds.size() != 1 || sa.getPayCosts().getCostParts().stream().noneMatch(part ->
                    part instanceof CostRemoveAnyCounter remove && remove.counter == null
                            && remove.payCostFromSource())) {
                return;
            }
            CounterType kind = kinds.iterator().next();
            Cost payment = sa.getPayCosts().copy();
            payment.getCostParts().replaceAll(part -> part instanceof CostRemoveAnyCounter remove
                    && remove.counter == null && remove.payCostFromSource()
                    ? new CostRemoveCounter(remove.getAmount(), kind, remove.getType(),
                            remove.getTypeDescription(), List.of(ZoneType.Battlefield),
                            remove.oneOrMore)
                    : part);
            sa.setPayCosts(payment);
        }

        /**
         * Does what Forge's `MagicStack.add` does for a mana ability besides resolving it, which
         * `playNoStack` leaves out: counts the activation, and fires the abilities that trigger on
         * one, as "Whenever you activate an exhaust ability" and "whenever you cast an instant or
         * sorcery spell or activate an ability" do.
         */
        private void noteManaActivation(SpellAbility sa) {
            getGame().getStack().addAbilityActivatedThisTurn(sa);
            Map<AbilityKey, Object> activation = AbilityKey.newMap();
            activation.put(AbilityKey.Activator, player);
            activation.put(AbilityKey.SpellAbility, sa);
            getGame().getTriggerHandler().runTrigger(TriggerType.SpellAbilityCast, activation, true);
            getGame().getTriggerHandler().runTrigger(TriggerType.AbilityCast, activation, true);
        }

        /** Activates a mana ability as Forge's own stack would ({@link #noteManaActivation}). */
        private boolean activateMana(SpellAbility mana) {
            // Forge's AI pays a mana ability's printed cost unless the cost is adjusted first, so
            // "activated abilities cost {3} more to activate" would add nothing.
            Cost printed = mana.getPayCosts();
            mana.setPayCosts(forge.game.cost.CostAdjustment.adjust(printed, mana, false));
            try {
                if (!ComputerUtil.playNoStack(player, mana, getGame(), true)) {
                    return false;
                }
            } finally {
                mana.setPayCosts(printed);
            }
            noteManaActivation(mana);
            return true;
        }

        /**
         * The player the script has help to pay for `sa` with assist, or nobody. Forge asks each time
         * it works out the cost, also only to see whether it can be paid while the card is not on
         * the stack yet, so the answers are taken only as the cost is paid. Vellum doesn't ask
         * which player where only one could help enough.
         */
        @Override
        public Player choosePlayerToAssistPayment(FCollectionView<Player> options, SpellAbility sa, String title, int max) {
            boolean paying = sa.getHostCard().isInZone(ZoneType.Stack);
            int at = run.next;
            if (at < run.steps.size() && run.isAnswerFor(run.steps.get(at), player, "assist-helper")) {
                JsonObject pick = run.steps.get(at).getAsJsonObject("pick");
                if (paying) {
                    run.next++;
                }
                return pick.get("pick").getAsString().equals("Player") ? (Player) run.resolvePick(pick, List.copyOf(options)) : null;
            }
            for (Player option : options) {
                if (at < run.steps.size() && run.isAnswerFor(run.steps.get(at), option, "assist-pay")) {
                    return option;
                }
            }
            return null;
        }

        /** Pays what the script has this player pay for assist, with the sources Vellum tapped. */
        @Override
        public boolean helpPayForAssistSpell(ManaCostBeingPaid cost, SpellAbility sa, int max, int requested) {
            int at = run.next;
            while (at < run.steps.size() && !run.isAnswerFor(run.steps.get(at), player, "assist-pay")) {
                at++;
            }
            if (at == run.steps.size()) {
                return true;
            }
            JsonObject pick = run.steps.get(at).getAsJsonObject("pick");
            int amount = pick.get("n").getAsInt();
            if (sa.getHostCard().isInZone(ZoneType.Stack)) {
                run.next = at + 1;
                if (amount > 0) {
                    floatTaps(sa, pick.getAsJsonArray("taps"), false);
                    ManaCostBeingPaid share = new ManaCostBeingPaid(ManaCost.get(amount));
                    if (!ComputerUtilMana.payManaCost(share, sa, player, false)) {
                        throw new StepFailed("Forge could not pay {" + amount + "} to assist " + sa);
                    }
                }
            }
            cost.decreaseGenericMana(amount);
            return true;
        }

        @Override
        public boolean playChosenSpellAbility(SpellAbility sa) {
            if (sa.isManaAbility()) {
                JsonArray taps = run.taps;
                run.taps = null;
                floatTaps(sa, taps, true);
                if (!activateMana(sa)) {
                    throw new StepFailed("Forge could not activate " + sa);
                }
                // A mana ability does not use the stack (CR 605.3b), so the player's next
                // priority is the decision the asserts after the activation apply to. A choice
                // the activation asked for (such as which replacement effect applies to the
                // mana) cleared `stopped` as it was answered, so set it again here.
                run.stopped = true;
                return true;
            }
            if (sa.isLandAbility()) {
                if (!sa.canPlay()) {
                    throw new StepFailed("Forge does not allow " + sa);
                }
                sa.resolve();
                return true;
            }
            int before = getGame().getStack().size();
            // Forge chains the selected modes during casting, before calling for targets.
            // The AI pays from the mana pool first, so the sources
            // Vellum tapped go there before Forge pays the spell's costs.
            boolean played;
            List<Mana> floating = new ArrayList<>();
            player.getManaPool().forEach(floating::add);
            List<Mana> kept = new ArrayList<>();
            JsonArray keepMana = run.keepMana;
            run.keepMana = null;
            try {
                boolean tapping = run.taps != null;
                floatTaps(sa);
                if (tapping) {
                    chooseHalves(sa);
                    if (keepMana == null) {
                        keepFloating(sa, floating, kept);
                    } else {
                        keepRecordedMana(keepMana, kept);
                    }
                }
                if (sa.isTurnFaceUp() && sa.getPayCosts() != null
                        && run.isAnswerFor(run.peekPastAsserts(), player, "discard")) {
                    // Turning a card face up is a special action that Forge pays here, not through
                    // `playSpellAbilityNoStack`. Replay Vellum's choice of the card a morph cost
                    // discards (CR 702.37e: turning a face-down permanent face up pays its morph cost).
                    Cost payment = sa.getPayCosts().copy();
                    payment.getCostParts().replaceAll(part -> part instanceof CostDiscard discard
                            && "Card".equals(discard.getType()) && discard.getAbilityAmount(sa) == 1
                            ? run.new ScriptedDiscard(discard) : part);
                    sa.setPayCosts(payment);
                }
                if (sa.isTurnFaceUp() && sa.getPayCosts() != null
                        && run.isAnswerFor(run.peekPastAsserts(), player, "choose")) {
                    // Replay Vellum's choice of the card a morph cost reveals, in the same way.
                    Cost payment = sa.getPayCosts().copy();
                    payment.getCostParts().replaceAll(part -> part instanceof CostReveal reveal
                            && reveal.getRevealFrom().equals(List.of(ZoneType.Hand))
                            && reveal.getAbilityAmount(sa) == 1
                            ? run.new ScriptedChoice(reveal,
                                    new ArrayDeque<>(List.of(run.takeFor(player, "choose"))), "Hand")
                            : part);
                    sa.setPayCosts(payment);
                }
                promiseGift(sa);
                nameRemovedCounters(sa);
                exileGrantingCard(sa);
                played = scriptCastPayment(sa, tapping && floating.isEmpty(),
                        // Entwine asks for no mode, but its targets too are on the parts
                        // Forge attaches as it casts.
                        // Where an opponent chooses the mode, the script has that player's answer,
                        // and the caster still chooses the targets.
                        run.scriptedModes(player, sa) || sa.isEntwine() || Run.countsKicks(sa)
                                || sa.getApi() == ApiType.Charm && sa.hasParam("Chooser")
                                ? spell -> run.chooseTargets(player, spell)
                                : run.splicedCast ? spell -> run.chooseUnchosenTargets(player, spell)
                                : Run.announcesCreatureType(sa)
                                        ? spell -> spell.getHostCard().setChosenType(run.announcedType)
                                : Run.announcesOpponent(sa)
                                        ? spell -> run.chooseTargetsForOpponent(player, spell)
                                : !run.announcedPayments.isEmpty() || run.announcedNumber != null
                                        ? run::givePayments
                                : Run.paysPrintedCostAsScripted(sa) ? Run::withoutPrintedCost : null);
                if (played && run.exilePayment != null && !run.exilePayment.exile().isEmpty()) {
                    throw new StepFailed("unused exile picks for " + sa);
                }
                if (played && run.returnPayment != null && !run.returnPayment.isEmpty()) {
                    throw new StepFailed("unused return-to-hand picks for " + sa);
                }
                // A static ability adds "by foraging" as Forge casts the spell, too late to script it.
                // The AI's Food must then be the one the script names.
                List<Card> foraged = new ArrayList<>();
                sa.getPaidList(CostForage.HashLKIListKey).forEach(foraged::add);
                if (played && run.sacrificePayment != null && !run.sacrificePayment.isEmpty() && foraged.size() == 1) {
                    run.resolvePick(run.sacrificePayment.poll(), foraged);
                }
                // So is a sacrifice that another permanent adds to the cost of an ability or a spell, as
                // "Activated abilities of nontoken Rebels cost an additional 'Sacrifice a land'" does. The AI's
                // picks must then be those the script names.
                List<Card> sacrificed = new ArrayList<>();
                sa.getPaidList("Sacrificed").forEach(sacrificed::add);
                if (played && run.sacrificePayment != null
                        && run.sacrificePayment.size() == sacrificed.size()) {
                    while (!run.sacrificePayment.isEmpty()) {
                        sacrificed.remove(run.resolvePick(run.sacrificePayment.poll(), sacrificed));
                    }
                }
                if (played && run.sacrificePayment != null && !run.sacrificePayment.isEmpty()) {
                    throw new StepFailed("unused sacrifice picks for " + sa);
                }
                if (played && run.conspirePayment != null && !run.conspirePayment.isEmpty()) {
                    throw new StepFailed("unused conspire picks for " + sa);
                }
            } finally {
                kept.forEach(player.getManaPool()::addManaNoEvent);
                player.updateManaForView();
                run.splicedCast = false;
                run.exilePayment = null;
                run.returnPayment = null;
                run.sacrificePayment = null;
                run.conspirePayment = null;
            }
            if (!played) {
                if (run.paymentDoubt != null) {
                    throw new Unsupported("Forge's AI could not make " + run.paymentDoubt);
                }
                throw new StepFailed("Forge did not play " + sa + " (stack " + before + ")");
            }
            return true;
        }

        /**
         * Forge's AI can require a color that avoids a spell's drawback or decline to pay life
         * for Phyrexian mana. Replay a scripted cast with its legal costs (CR 601.2f–h).
         */
        private boolean scriptCastPayment(SpellAbility spell, boolean recordedTaps, Consumer<SpellAbility> prepare) {
            String lifePreference = "AIPhyrexianPayment";
            String colorPreference = "ManaNeededToAvoidNegativeEffect";
            var face = spell.getCardState();
            boolean lifeForXSpell = recordedTaps && paysXSpellWithLife(spell);
            int lifeSymbols = recordedTaps ? phyrexianPaidWithLife(spell) : 0;
            if (lifeSymbols == 0 && (!spell.isSpell() || !lifeForXSpell && !spell.hasParam(lifePreference)
                    && !spell.getHostCard().hasSVar(colorPreference)
                    && (face == null || !face.hasSVar(colorPreference)))) {
                return ComputerUtil.handlePlayingSpellAbility(player, spell, prepare);
            }
            if (prepare == null && !getGame().getStack().hasLegalTargeting(spell)) {
                return false;
            }
            List<Runnable> restore = new ArrayList<>();
            try {
                // Forge rebuilds a card from its printed data when it moves to the stack.
                // Change the AI preferences on that card just before Forge pays its cost.
                return ComputerUtil.handlePlayingSpellAbility(player, spell, paying -> {
                    if (prepare != null) {
                        prepare.accept(paying);
                    }
                    if (lifeForXSpell) {
                        Cost costs = paying.getPayCosts().copy();
                        costs.getCostParts().replaceAll(part -> part instanceof CostPartMana
                                ? new CostPartMana(new ManaCost("X"), null) : part);
                        costs.getCostParts().add(new CostPayLife("2", null));
                        paying.setPayCosts(costs);
                        paying.setSpendPhyrexianMana(true);
                    }
                    if (lifeSymbols > 0) {
                        // An activated ability stays on its permanent, so give it its cost back.
                        Cost printed = paying.getPayCosts();
                        Cost costs = printed.copy();
                        costs.getCostParts().replaceAll(part -> part instanceof CostPartMana mana
                                ? new CostPartMana(withoutPhyrexian(mana.getMana()), null) : part);
                        costs.getCostParts().add(new CostPayLife(String.valueOf(2 * lifeSymbols), null));
                        paying.setPayCosts(costs);
                        paying.setSpendPhyrexianMana(true);
                        restore.add(() -> paying.setPayCosts(printed));
                    }
                    String life = paying.getParam(lifePreference);
                    if (life != null) {
                        paying.removeParam(lifePreference);
                        restore.add(() -> paying.putParam(lifePreference, life));
                    }
                    Card card = paying.getHostCard();
                    String color = card.getSVar(colorPreference);
                    if (!color.isEmpty()) {
                        card.removeSVar(colorPreference);
                        restore.add(() -> card.setSVar(colorPreference, color));
                    }
                });
            } finally {
                restore.forEach(Runnable::run);
            }
        }

        /**
         * For an {X} spell with one Phyrexian symbol, the X recorded in the trace can use
         * every mana made by its taps. Pay 2 life for the other symbol (CR 601.2b).
         * Forge's AI can spend that color on the Phyrexian symbol first and leave X unpaid.
         */
        private boolean paysXSpellWithLife(SpellAbility spell) {
            Integer x = spell.getXManaCostPaid();
            if (spell.getPayCosts() == null || x == null || x <= 0 || x != player.getManaPool().totalMana()) {
                return false;
            }
            ManaCost mana = spell.getPayCosts().getTotalMana();
            return mana.getGenericCost() == 0 && mana.countX() == 1
                    && mana.getPhyrexianCount() == 1 && mana.getCMC() == 1;
        }

        /**
         * How many Phyrexian symbols of the cost Vellum paid with life: all of them when the
         * recorded taps make exactly the mana the rest of the cost needs, and otherwise none.
         * Forge's AI can spend that color on a Phyrexian symbol first and leave the generic
         * part unpaid (CR 107.4f, 601.2f).
         */
        private int phyrexianPaidWithLife(SpellAbility spell) {
            if (spell.getPayCosts() == null || spell.getPayCosts().getCostMana() == null) {
                return 0;
            }
            ManaCost mana = spell.getPayCosts().getCostMana().getMana();
            int symbols = mana.getPhyrexianCount();
            if (symbols == 0 || mana.countX() > 0) {
                return 0;
            }
            ManaCostBeingPaid due = new ManaCostBeingPaid(mana);
            forge.game.cost.CostAdjustment.adjust(due, spell, player, null, true, false);
            return due.getConvertedManaCost() - symbols == player.getManaPool().totalMana() ? symbols : 0;
        }

        /** The mana cost without its Phyrexian symbols. */
        private static ManaCost withoutPhyrexian(ManaCost mana) {
            List<forge.card.mana.ManaCostShard> shards = new ArrayList<>();
            mana.forEach(shard -> {
                if (!shard.isPhyrexian()) {
                    shards.add(shard);
                }
            });
            var left = shards.iterator();
            return new ManaCost(new forge.card.mana.IParserManaCost() {
                @Override
                public boolean hasNext() {
                    return left.hasNext();
                }

                @Override
                public forge.card.mana.ManaCostShard next() {
                    return left.next();
                }

                @Override
                public int getTotalGenericCost() {
                    return mana.getGenericCost();
                }
            });
        }

        /**
         * Replays which opponent a gift is promised to (CR 702.174a), which Vellum asks as the
         * spell is cast when there are several opponents.
         */
        private void promiseGift(SpellAbility sa) {
            if (sa.getPayCosts() == null || !sa.getPayCosts().hasSpecificCostType(CostPromiseGift.class)
                    || sa.getPayCosts().getCostParts().stream().anyMatch(part -> part instanceof Run.ScriptedPromise)) {
                return;
            }
            JsonObject pick = run.takeFor(player, "choose-player");
            if (pick != null) {
                run.scriptPromise(sa, pick);
            }
        }

        /** How many objects were on Vellum's stack as it asked for the mode `step` chooses. */
        private static int modeDepth(JsonObject step) {
            return step.has("mode_depth") ? step.get("mode_depth").getAsInt() : 0;
        }

        @Override
        public List<AbilitySub> chooseModeForAbility(SpellAbility sa, List<AbilitySub> possible,
                int min, int max, boolean allowRepeat) {
            if (max == 0) {
                // "Choose up to X" with X at 0: Vellum asks nothing (CR 700.2b).
                return new ArrayList<>();
            }
            if (!run.scriptedModes(player, sa)) {
                // "If it was kicked, choose both instead": Vellum chooses every mode without
                // asking, so the script has no answer for them.
                if (!allowRepeat && min == possible.size()
                        && min == sa.getAdditionalAbilityList("Choices").size()) {
                    return new ArrayList<>(possible);
                }
                return super.chooseModeForAbility(sa, possible, min, max, allowRepeat);
            }
            // Vellum identifies modes by their printed position even when Forge has filtered
            // out illegal choices. Forge sorts and copies the chosen modes before targeting.
            List<AbilitySub> printed = sa.getAdditionalAbilityList("Choices");
            List<AbilitySub> chosen = new ArrayList<>();
            // The next modes in the script may be those of an ability that triggered on this
            // spell, which Vellum asked for with one more object on the stack.
            int depth = modeDepth(run.peekPastAsserts());
            // An ability that triggers as an advance arrives asks for its mode before anyone has
            // priority there, so the advance is still running once the mode is chosen.
            Run.Mode advancing = run.mode == Run.Mode.ADVANCE ? run.mode : null;
            if (advancing != null) {
                if (!run.reached()) {
                    return super.chooseModeForAbility(sa, possible, min, max, allowRepeat);
                }
                run.mode = Run.Mode.PLAY;
            }
            while (run.isAnswer(run.peekPastAsserts(), player, MODE_ANSWERS)
                    && modeDepth(run.peekPastAsserts()) == depth) {
                JsonObject pick = run.take(player, MODE_ANSWERS, "choose a mode");
                if ("Pass".equals(pick.get("pick").getAsString())) {
                    break;
                }
                int index = pick.get("n").getAsInt();
                if (index < 0 || index >= printed.size() || !possible.contains(printed.get(index))
                        || (!allowRepeat && chosen.contains(printed.get(index)))) {
                    throw new StepFailed("unavailable printed mode " + (index + 1) + " for " + sa);
                }
                chosen.add(printed.get(index));
            }
            if (advancing != null) {
                run.mode = advancing;
            }
            // Vellum announces a spell's modes before its X (CR 601.2b), where `prepare` reads
            // the X of any other spell before anything else.
            JsonObject x = run.takeFollowing(player, Set.of("X"));
            if (x != null) {
                sa.setXManaCostPaid(x.get("n").getAsInt());
            }
            if (chosen.size() < min || chosen.size() > max) {
                throw new StepFailed("expected " + min + " to " + max + " scripted modes for " + sa
                        + ", got " + chosen.size());
            }
            return chosen;
        }

        /**
         * Pays each monocolored hybrid symbol, such as {2/W}, with its color where the pool has
         * that color, as Vellum did, and with {2} elsewhere (CR 601.2b: "the player announces the
         * nonhybrid equivalent cost they intend to pay"). Forge's AI spends each mana on the
         * first symbol that takes it, so it paid half of a {2/R} with the {W} that a {2/W} needed
         * and then tapped more lands than Vellum.
         */
        void chooseHalves(SpellAbility paying) {
            if (paying.getPayCosts() == null) {
                return;
            }
            StringBuilder cost = new StringBuilder();
            Map<Byte, Integer> used = new java.util.HashMap<>();
            ManaCost printed = paying.getPayCosts().getTotalMana();
            List<Byte> halves = new ArrayList<>();
            for (forge.card.mana.ManaCostShard shard : printed) {
                if (shard.isOr2Generic()) {
                    halves.add(shard.getColorMask());
                } else {
                    cost.append(shard.toShortString()).append(' ');
                    used.merge(shard.getColorMask(), 1, Integer::sum);
                }
            }
            if (halves.isEmpty()) {
                return;
            }
            int generic = printed.getGenericCost();
            for (byte color : halves) {
                if (player.getManaPool().getAmountOfColor(color) > used.getOrDefault(color, 0)) {
                    used.merge(color, 1, Integer::sum);
                    cost.append(forge.card.MagicColor.toShortString(color)).append(' ');
                } else {
                    generic += 2;
                }
            }
            ManaCost nonhybrid = new ManaCost(generic + " " + cost.toString().trim());
            Cost payment = paying.getPayCosts().copy();
            payment.getCostParts().replaceAll(part -> part instanceof CostPartMana
                    ? new CostPartMana(nonhybrid, null) : part);
            paying.setPayCosts(payment);
        }

        /**
         * Where the taps of this payment made exactly its mana cost, Vellum paid with that mana
         * and kept what floated before, as when its player chose to tap a land while {U} floated.
         * Forge's AI pays from the pool in its own order, so take the older mana out, into
         * `kept`, until the payment is done.
         */
        void keepFloating(SpellAbility paying, List<Mana> floating, List<Mana> kept) {
            if (floating.isEmpty() || paying.getPayCosts() == null || paying.getPayCosts().hasXInAnyCostPart()) {
                return;
            }
            int made = 0;
            for (Mana mana : player.getManaPool()) {
                if (floating.stream().noneMatch(old -> old == mana)) {
                    made++;
                }
            }
            if (made != paying.getPayCosts().getTotalMana().getCMC()) {
                return;
            }
            for (var pool = player.getManaPool().iterator(); pool.hasNext();) {
                Mana mana = pool.next();
                if (floating.stream().anyMatch(old -> old == mana)) {
                    kept.add(mana);
                    pool.remove();
                }
            }
        }

        /** Set aside the unspent mana of an explicit payment plan until the cost has been paid (CR 601.2h). */
        void keepRecordedMana(JsonArray amounts, List<Mana> kept) {
            byte[] colors = forge.card.mana.ManaAtom.MANATYPES;
            for (int i = 0; i < colors.length; i++) {
                int remaining = amounts.get(i).getAsInt();
                for (var pool = player.getManaPool().iterator(); remaining > 0 && pool.hasNext();) {
                    Mana mana = pool.next();
                    if (mana.getColor() != colors[i]) {
                        continue;
                    }
                    if (mana.getManaAbility() != null && (Run.remembers(mana.getManaAbility())
                            || mana.isPersistentMana() || mana.isCombatMana())) {
                        continue;
                    }
                    kept.add(mana);
                    pool.remove();
                    remaining--;
                }
                if (remaining != 0) {
                    throw new StepFailed("Forge lacks the recorded unspent mana " + amounts);
                }
            }
        }

        /**
         * Taps each mana source Vellum tapped for the payment of `paying`, an untapped permanent
         * of that name this player controls, for mana in the pool. Left to the AI, the payment
         * could tap another source than Vellum did, as Winds of Abandon paid with the only Swamp
         * left no {B} for Drudge Skeletons' regeneration. A tap is a name, or for a source of
         * recorded mana an object naming the color and restriction, plus the amount when
         * tapping also sacrificed the source. For the others the trace
         * does not say which color a source of several made, so sources of one color go first,
         * and each of several then makes a color the cost still needs, if any.
         */
        void floatTaps(SpellAbility paying) {
            JsonArray names = run.taps;
            run.taps = null;
            floatTaps(paying, names, false);
        }

        void floatTaps(SpellAbility paying, JsonArray names, boolean ordered) {
            if (names == null) {
                return;
            }
            List<Card> sources = new ArrayList<>();
            Map<Card, JsonObject> made = new java.util.HashMap<>();
            for (JsonElement tap : names) {
                JsonObject known = tap.isJsonObject() ? tap.getAsJsonObject() : null;
                String name = known != null ? known.get("card").getAsString() : tap.getAsString();
                Card found = null;
                // A card that makes mana from its owner's hand, as Simian Spirit Guide.
                boolean inHand = known != null && known.has("hand");
                // A source that removes a counter for mana, as Pentad Prism, can do so again
                // and while tapped.
                boolean untapped = known != null && known.has("untapped");
                for (Card card : player.getCardsIn(inHand ? ZoneType.Hand : ZoneType.Battlefield)) {
                    if ((untapped || !card.isTapped() && !sources.contains(card)) && Run.named(card, name)
                            && !card.getManaAbilities().isEmpty()) {
                        found = card;
                        break;
                    }
                }
                if (found == null) {
                    throw new StepFailed("Forge has no untapped " + name + " to tap for mana"
                            + (inHand ? " in hand" : ""));
                }
                sources.add(found);
                if (known != null) {
                    made.put(found, known);
                }
            }
            String modeMana = run.modeMana(player, paying);
            // A sacrificed source can provide another land's reflected color before it leaves.
            if (!ordered && made.values().stream().noneMatch(tap -> tap.has("ability") || tap.has("sacrifice"))) {
                // A tap with a recorded color goes first: a source without one takes any color the
                // cost still needs, which could be the one a recorded source was to leave it.
                // Of like sources, a snow permanent goes last. Forge pays generic mana with mana that is
                // not snow mana first, and then removes from the pool the first mana of that color,
                // whatever made it. With the snow mana first, it counted the other mana as spent twice
                // and the snow mana as never spent.
                sources.sort(java.util.Comparator.<Card>comparingInt(
                        card -> made.containsKey(card) ? 0 : manaOptions(card).size())
                        .thenComparing(Card::isSnow));
            }
            for (Card card : sources) {
                JsonObject recorded = made.get(card);
                if (recorded != null && recorded.has("ability")) {
                    floatPricedTap(card, recorded);
                    continue;
                }
                if (recorded != null && recorded.has("hand")) {
                    SpellAbility mana = card.getManaAbilities().get(0);
                    mana.setActivatingPlayer(player);
                    if (!activateMana(mana)) {
                        throw new StepFailed("Forge could not activate " + mana + " from hand");
                    }
                    continue;
                }
                List<Map.Entry<SpellAbility, String>> options = new ArrayList<>(manaOptions(card));
                // "{T}, Sacrifice X Goats: Add X mana of any one color" is not what a recorded
                // tap of one mana used, and with no Goats it makes nothing.
                if (recorded == null) {
                    options.removeIf(option -> option.getKey().getPayCosts().getCostParts().stream()
                            .anyMatch(part -> part instanceof CostSacrifice && "X".equals(part.getAmount())));
                }
                if (options.isEmpty()) {
                    throw new StepFailed("Forge has no free mana ability on " + card);
                }
                Map.Entry<SpellAbility, String> pick = options.get(0);
                boolean printedTap = recorded != null && recorded.has("printed_tap");
                if (printedTap) {
                    // Replay the printed ability. Forge applies the live mana replacement.
                    pick = options.stream()
                            .filter(option -> option.getKey().getPayCosts().hasSpecificCostType(CostTap.class))
                            .findFirst()
                            .orElseThrow(() -> new StepFailed("Forge has no printed tap ability on " + card));
                } else if (recorded != null) {
                    pick = painless(card, options, recorded(card, options, recorded));
                } else {
                    for (Map.Entry<SpellAbility, String> option : options) {
                        if (needs(paying, option.getValue(), modeMana)) {
                            pick = option;
                            break;
                        }
                        // Mana of any color is made in the first color the cost still needs.
                        if (option.getKey().getManaPart().isAnyMana()) {
                            String color = java.util.stream.Stream.of("W", "U", "B", "R", "G")
                                    .filter(c -> needs(paying, c, modeMana)).findFirst().orElse(null);
                            if (color != null) {
                                pick = Map.entry(option.getKey(), color);
                                break;
                            }
                        }
                    }
                }
                SpellAbility mana = pick.getKey();
                // The ability keeps the player last offered it, who gets its mana.
                mana.setActivatingPlayer(player);
                forge.game.spellability.AbilityManaPart part = activeManaPart(card, mana);
                if (part.isComboMana()
                        || mana.getApi() == ApiType.ManaReflected
                        || recorded != null && !printedTap && part.isAnyMana()
                        || recorded == null && part.isAnyMana() && !pick.getValue().equals("Any")) {
                    // Forge offers mana of any color only in the colors of the express choice.
                    part.setExpressChoice(pick.getValue());
                }
                if (!activateMana(mana)) {
                    throw new StepFailed("Forge could not tap " + card + " for mana");
                }
            }
            if (System.getenv("VELLUM_FORGE_TRACE") != null) {
                run.notes.add("floated for " + paying.getHostCard() + ": " + player.getManaPool().totalMana() + " cost " + paying.getPayCosts());
            }
        }

        /**
         * An ability a permanent grants may cost "Exile [that permanent]", as The Dominion
         * Bracelet's. Forge's AI declines to exile its own Equipment, so decide it here.
         */
        private static void exileGrantingCard(SpellAbility sa) {
            if (sa.getPayCosts() == null || sa.getPayCosts().getCostParts().stream().noneMatch(
                    part -> part instanceof CostExile exile && "OriginalHost".equals(exile.getType()))) {
                return;
            }
            Cost payment = sa.getPayCosts().copy();
            payment.getCostParts().replaceAll(part -> part instanceof CostExile exile
                    && "OriginalHost".equals(exile.getType())
                    ? new CostExile(exile.getAmount(), exile.getType(), exile.getTypeDescription(), exile.getFrom().get(0)) {
                        @Override
                        @SuppressWarnings("unchecked")
                        public <T> T accept(forge.game.cost.ICostVisitor<T> visitor) {
                            return (T) PaymentDecision.card(sa.getOriginalHost());
                        }
                    } : part);
            sa.setPayCosts(payment);
        }

        /**
         * The mana ability of `card` and the color, among `options`, that made the mana the
         * trace recorded in `made`: of the color it names, restricted ("Spend this mana only
         * ...") or not as it says. Mana of any color ("Any") is made as the color named.
         */
        static Map.Entry<SpellAbility, String> recorded(
                Card card, List<Map.Entry<SpellAbility, String>> options, JsonObject made) {
            String color = made.get("color").getAsString();
            boolean restricted = made.get("restricted").getAsBoolean();
            // The exporter can't always tell that a tap sacrificed its source: a grant such as
            // Cryptolith Rite's makes any color too, but Forge gives it only to the permanents it
            // applies to. So where no other ability makes the mana, one that sacrifices does.
            for (boolean sacrificing : made.has("sacrifice") ? new boolean[] {true} : new boolean[] {false, true}) {
                // Prefer an ability that pays no life (such as a Forest tap from Yavimaya) over
                // one that costs life (such as Nurturing Peatland's own {T}, Pay 1 life).
                for (boolean payingLife : new boolean[] {false, true}) {
                    Map.Entry<SpellAbility, String> other = null;
                    for (Map.Entry<SpellAbility, String> option : options) {
                        SpellAbility ability = option.getKey();
                        forge.game.spellability.AbilityManaPart part = ability.getManaPart();
                        // "Equal to the sacrificed artifact's mana value" is nothing until the
                        // cost is paid, so no amount can be compared.
                        if (ability.getSVar(ability.getParamOrDefault("Amount", "1")).startsWith("Sacrificed$")
                                && Run.remembers(part) == restricted && option.getValue().equals(color)) {
                            return Map.entry(ability, color);
                        }
                        boolean sacrifice = ability.getPayCosts().getCostParts().stream()
                                .anyMatch(cost -> cost instanceof CostSacrifice && cost.payCostFromSource());
                        if (sacrifice != sacrificing) {
                            continue;
                        }
                        if (ability.getPayCosts().hasSpecificCostType(CostPayLife.class) != payingLife) {
                            continue;
                        }
                        // "Add {G} for each creature you control" with none adds nothing, while
                        // the type another effect gives the land still adds {G}.
                        int makes = forge.game.ability.AbilityUtils.calculateAmount(
                                card, ability.getParamOrDefault("Amount", "1"), ability);
                        if (makes == 0) {
                            continue;
                        }
                        // "Add three mana of any one color" is recorded as three units of the color.
                        boolean asMuch = makes == (made.has("amount") ? made.get("amount").getAsInt() : 1)
                                || made.has("units") && makes * option.getValue().split(" ").length
                                        == made.get("units").getAsInt();
                        if (sacrifice && (ability.getPayCosts().getCostParts().size() != 2
                                || !ability.getPayCosts().hasSpecificCostType(CostTap.class)
                                || !asMuch)) {
                            continue;
                        }
                        boolean kind = Run.remembers(part) == restricted;
                        // An ability that makes two of a color offers it as "U U".
                        List<String> product = List.of(option.getValue().split(" "));
                        boolean ofColor = product.stream().allMatch(color::equals);
                        // "Add {R}{G}." offers "R G", and the trace names one of its colors.
                        if (kind && !ofColor && other == null && product.contains(color)) {
                            other = Map.entry(option.getKey(), color);
                        }
                        if (kind && (ofColor || part.isAnyMana() && !color.equals("C"))) {
                            // Prefer the ability that makes as much mana as was recorded.
                            if (!made.has("units")
                                    || part.getOrigProduced().split(" ").length * makes == made.get("units").getAsInt()) {
                                return Map.entry(option.getKey(), color);
                            }
                            if (other == null) {
                                other = Map.entry(option.getKey(), color);
                            }
                        }
                    }
                    if (other != null) {
                        // No free ability makes as much as was recorded. The exporter says how much
                        // where the source could have been sacrificed for it instead.
                        Map.Entry<SpellAbility, String> sacrificed = sacrificing || !made.has("units")
                                ? null : sacrificedFor(card, options, made);
                        return sacrificed != null ? sacrificed : other;
                    }
                }
            }
            if (!made.has("sacrifice")) {
                // The exporter takes a granted "{T}: Add {U}" in the scenario for the ability
                // used, though this source may have none and was sacrificed for the mana.
                JsonObject sacrificed = made.deepCopy();
                sacrificed.addProperty("sacrifice", true);
                sacrificed.addProperty("amount", 1);
                return recorded(card, options, sacrificed);
            }
            throw new StepFailed("Forge's " + card + " has no mana ability that makes " + made);
        }

        /** The ability that sacrifices `card` for all the mana recorded in `made`, if it has one. */
        private static Map.Entry<SpellAbility, String> sacrificedFor(
                Card card, List<Map.Entry<SpellAbility, String>> options, JsonObject made) {
            String color = made.get("color").getAsString();
            for (Map.Entry<SpellAbility, String> option : options) {
                SpellAbility ability = option.getKey();
                boolean sacrifice = ability.getPayCosts().getCostParts().stream()
                        .anyMatch(cost -> cost instanceof CostSacrifice && cost.payCostFromSource());
                int makes = forge.game.ability.AbilityUtils.calculateAmount(
                        card, ability.getParamOrDefault("Amount", "1"), ability);
                List<String> product = List.of(option.getValue().split(" "));
                if (sacrifice && product.stream().allMatch(color::equals)
                        && product.size() * makes == made.get("units").getAsInt()) {
                    return Map.entry(ability, color);
                }
            }
            return null;
        }

        /**
         * Where an effect such as Deep Water's replaces the mana a land makes, its painless
         * ability makes the recorded color too, and a pain land's colored ability would cost
         * life that Vellum's player kept.
         */
        private Map.Entry<SpellAbility, String> painless(Card card,
                List<Map.Entry<SpellAbility, String>> options, Map.Entry<SpellAbility, String> pick) {
            boolean replaced = player.getGame().getCardsIn(ZoneType.Command).stream()
                    .filter(effect -> effect.getController() == player)
                    .anyMatch(effect -> effect.getReplacementEffects().stream()
                            .anyMatch(re -> re.getMode() == forge.game.replacement.ReplacementType.ProduceMana));
            if (!replaced || !card.isLand() || pick.getKey().getSubAbility() == null) {
                return pick;
            }
            return options.stream().filter(option -> option.getKey().getSubAbility() == null).findFirst()
                    .map(option -> Map.entry(option.getKey(), pick.getValue())).orElse(pick);
        }

        /** Activates a filter using mana floated by the preceding taps in the trace. */
        void floatPricedTap(Card card, JsonObject recorded) {
            String selector = recorded.get("ability").getAsString();
            SpellAbility mana = card.getManaAbilities().stream()
                    .filter(ability -> ability.toString().contains(selector))
                    .findFirst()
                    .orElse(null);
            // A land that an effect made an Island has lost its printed abilities (CR 305.7), so
            // without a recorded price it made the mana with the ability of the type it gained.
            if (mana == null && recorded.has("spent")) {
                throw new StepFailed("Forge has no " + selector + " on " + card);
            }
            boolean paid = false;
            if (mana != null) {
                mana.setActivatingPlayer(player);
                forge.game.spellability.AbilityManaPart part = mana.getManaPart();
                if (part == null) {
                    // The ability asks for the color as it resolves, as Nykthos's does.
                    run.tappedColor = recorded.get("colors").getAsString();
                } else if (part.isComboMana() || part.isAnyMana()) {
                    part.setExpressChoice(recorded.get("colors").getAsString());
                }
                try {
                    paid = recorded.has("spent")
                            ? playWithRecordedMana(mana, recorded.getAsJsonArray("spent"))
                            : activateMana(mana);
                } finally {
                    run.tappedColor = null;
                }
            }
            if (!paid) {
                // The printed ability can't be paid, as Gemstone Mine with no mining counter left.
                // Vellum made the mana with another ability of the card, such as the tap ability a
                // basic land type gives it, so activate the free one that makes that color.
                String color = recorded.get("colors").getAsString();
                for (Map.Entry<SpellAbility, String> option : manaOptions(card)) {
                    SpellAbility other = option.getKey();
                    forge.game.spellability.AbilityManaPart otherPart = other.getManaPart();
                    if (other == mana || !option.getValue().equals(color) && !otherPart.isAnyMana()) {
                        continue;
                    }
                    other.setActivatingPlayer(player);
                    if (otherPart.isComboMana() || otherPart.isAnyMana()) {
                        otherPart.setExpressChoice(color);
                    }
                    if (ComputerUtilCost.canPayCost(other, player, true)
                            && activateMana(other)) {
                        return;
                    }
                }
                // Under a replacement such as Deep Water's, another ability of the card made this
                // color: with no charge counter, Vivid Grove's "{T}: Add {G}" makes {U}.
                List<Map.Entry<SpellAbility, String>> others = manaOptions(card).stream()
                        .filter(option -> option.getKey() != mana).toList();
                if (others.size() == 1) {
                    SpellAbility other = others.get(0).getKey();
                    other.setActivatingPlayer(player);
                    byte wanted = forge.card.MagicColor.fromName(color);
                    int before = player.getManaPool().getAmountOfColor(wanted);
                    if (ComputerUtilCost.canPayCost(other, player, true) && activateMana(other)
                            && player.getManaPool().getAmountOfColor(wanted) > before) {
                        return;
                    }
                }
                throw new StepFailed("Forge could not activate " + selector + " on " + card + " after its prerequisite taps");
            }
        }

        /** Pays the original cost with the chosen mana. Restore the rest before resolving. */
        boolean playWithRecordedMana(SpellAbility ability, JsonArray spent) {
            ManaPool pool = player.getManaPool();
            List<Mana> reserved = new ArrayList<>();
            try {
                int[] needed = new int[ManaAtom.MANATYPES.length];
                int remaining = 0;
                for (int i = 0; i < needed.length; i++) {
                    needed[i] = spent.get(i).getAsInt();
                    remaining += needed[i];
                }
                // The trace says how much of each color was spent, but not which source made it.
                // Snow mana is spent last, since the payment these taps are for may need it:
                // Frostwalk Bastion's {1}{S} is paid with its own snow {C}.
                List<Mana> units = new ArrayList<>();
                pool.forEach(units::add);
                units.sort(java.util.Comparator.comparing(Mana::isSnow));
                Map<Mana, Integer> selected = new java.util.IdentityHashMap<>();
                for (Mana unit : units) {
                    int color = ManaAtom.getIndexOfFirstManaType(unit.getColor());
                    if (needed[color] > 0 && !unit.isRestricted()) {
                        selected.merge(unit, 1, Integer::sum);
                        needed[color]--;
                        remaining--;
                    }
                }
                if (remaining != 0) {
                    throw new StepFailed("Forge lacks the recorded mana for " + ability);
                }
                // Forge can represent two mana from the same source with the same object.
                // Leave exactly the recorded number of units available to pay the filter.
                for (var mana = pool.iterator(); mana.hasNext();) {
                    Mana unit = mana.next();
                    int count = selected.getOrDefault(unit, 0);
                    if (count > 0) {
                        selected.put(unit, count - 1);
                    } else {
                        reserved.add(unit);
                        mana.remove();
                    }
                }
                if (!ComputerUtilCost.canPayCost(ability, player, true)
                        || !new CostPayment(ability.getPayCosts(), ability)
                                .payComputerCosts(new AiCostDecision(player, ability, true))) {
                    return false;
                }
            } finally {
                reserved.forEach(pool::addManaNoEvent);
                player.updateManaForView();
            }
            AbilityUtils.resolve(ability);
            noteManaActivation(ability);
            return true;
        }

        /** Each mana ability of `card` with each color it can make, as a short color name. */
        static List<Map.Entry<SpellAbility, String>> manaOptions(Card card) {
            List<Map.Entry<SpellAbility, String>> options = new ArrayList<>();
            for (SpellAbility mana : card.getManaAbilities()) {
                if (!mana.getPayCosts().getTotalMana().isZero()) {
                    continue;
                }
                forge.game.spellability.AbilityManaPart part = mana.getManaPart();
                if (part == null) {
                    // The mana comes from a later part of the ability, after a choice that the
                    // payment does not record, as "Reveal any number of cards" does.
                    continue;
                }
                if (part.isComboMana()) {
                    // Colors a draft noted are read for the activating player.
                    mana.setActivatingPlayer(card.getController());
                    for (String color : part.getComboColors(mana).split(" ")) {
                        options.add(Map.entry(mana, color));
                    }
                } else if (mana.getApi() == ApiType.ManaReflected) {
                    mana.setActivatingPlayer(card.getController());
                    for (String color : forge.game.card.CardUtil.getReflectableManaColors(mana)) {
                        options.add(Map.entry(mana, forge.card.MagicColor.toShortString(color)));
                    }
                } else if (activeManaPart(card, mana) != part && activeManaPart(card, mana).isAnyMana()) {
                    for (String color : List.of("W", "U", "B", "R", "G")) {
                        options.add(Map.entry(mana, color));
                    }
                } else {
                    // Forge resolves the source's chosen color through mana(). Special mana
                    // also uses that method to set a choice, so leave it alone during inspection.
                    String produced = part.isSpecialMana() ? part.getOrigProduced() : fixedManaProduct(card, mana);
                    if (!produced.isEmpty()) {
                        options.add(Map.entry(mana, produced));
                    }
                }
            }
            return options;
        }

        /**
         * The part of `mana` that makes its mana now: its second effect's where the first's
         * condition fails and the second's holds, as Gemstone Caverns's "instead add one mana
         * of any color" with a luck counter.
         */
        private static forge.game.spellability.AbilityManaPart activeManaPart(Card card, SpellAbility mana) {
            SpellAbility next = mana.getSubAbility();
            if (mana.getApi() == ApiType.Mana && next != null && next.getApi() == ApiType.Mana
                    && next.getSubAbility() == null && next.getManaPart().isAnyMana()) {
                mana.setActivatingPlayer(card.getController());
                if (!mana.metConditions() && next.metConditions()) {
                    return next.getManaPart();
                }
            }
            return mana.getManaPart();
        }

        /** The color of a fixed tap can come from its second effect when its first is inactive. */
        private static String fixedManaProduct(Card card, SpellAbility mana) {
            forge.game.spellability.AbilityManaPart part = mana.getManaPart();
            SpellAbility next = mana.getSubAbility();
            if (mana.getApi() == ApiType.Mana && next != null && next.getApi() == ApiType.Mana
                    && next.getSubAbility() == null) {
                forge.game.spellability.AbilityManaPart alternative = next.getManaPart();
                if (!alternative.isComboMana() && !alternative.isAnyMana() && !alternative.isSpecialMana()
                        && Run.remembers(part) == Run.remembers(alternative)) {
                    mana.setActivatingPlayer(card.getController());
                    if (!mana.metConditions()) {
                        return next.metConditions() ? alternative.mana(next) : "";
                    }
                }
            }
            return part.mana(mana);
        }

        /** Whether the cost of `paying` has more shards of `color` than the pool has mana of it. */
        boolean needs(SpellAbility paying, String color, String modeMana) {
            if (paying.getPayCosts() == null) {
                return false;
            }
            boolean colorless = "C".equals(color);
            byte code = forge.card.MagicColor.fromName(color);
            if (code == 0 && !colorless) {
                return false;
            }
            int shards = 0;
            for (forge.card.mana.ManaCostShard shard : paying.getPayCosts().getTotalMana()) {
                if (colorless ? shard.isColorless() : shard.isMonoColor() && shard.isColor(code)) {
                    shards++;
                }
            }
            String symbol = "{" + color + "}";
            for (int at = modeMana.indexOf(symbol); at >= 0;
                    at = modeMana.indexOf(symbol, at + symbol.length())) {
                shards++;
            }
            return shards > player.getManaPool().getAmountOfColor(code);
        }

        boolean yes(Set<String> kinds, String question, boolean otherwise) {
            JsonObject pick = run.take(player, kinds, question);
            if (pick == null) {
                return otherwise;
            }
            if (pick.has("taps")) {
                agreedTaps = pick.getAsJsonArray("taps");
            }
            return switch (pick.get("pick").getAsString()) {
                case "Yes" -> true;
                case "No", "Done" -> false;
                default -> throw new StepFailed("a " + pick + " answer to " + question);
            };
        }

        /**
         * Vellum's answers to "exert" questions. Vellum asks about each attacker that can be
         * exerted, one at a time in battlefield order. Forge asks once, with the whole list, after
         * the attackers have tapped. The attackers that Vellum's answers exert are the ones Forge
         * exerts. If Vellum's script has no answer left, Forge's AI decides for the whole list.
         */
        @Override
        public List<Card> exertAttackers(List<Card> attackers) {
            List<Card> exerted = new ArrayList<>();
            for (Card attacker : attackers) {
                JsonObject pick = run.takeFor(player, "exert");
                if (pick == null) {
                    run.notes.add("unscripted: exert " + attacker + " for p" + run.seat(player) + " (AI answered)");
                    return super.exertAttackers(attackers);
                }
                if (pick.get("pick").getAsString().equals("Yes")) {
                    exerted.add(attacker);
                }
            }
            return exerted;
        }

        /** Queued enlist picks from `enlistAttackers`, consumed by `chooseCardsForCost`. */
        private final java.util.ArrayDeque<JsonObject> enlistPicks = new java.util.ArrayDeque<>();

        /** The purpose the exporter gives a choice of the one counter an effect may remove. */
        private static final String REMOVE_ONE = "remove-one-counter";

        @Override
        public forge.game.card.sticker.Sticker chooseSticker(List<forge.game.card.sticker.Sticker> options,
                Card target, SpellAbility sa, boolean isOptional) {
            stopIfAbandoned();
            JsonObject pick = isNextPurpose("choose-sticker")
                    ? run.take(player, Set.of("Mode"), "a sticker for " + target.getName()) : null;
            if (pick == null) {
                return super.chooseSticker(options, target, sa, isOptional);
            }
            // Vellum numbers the stickers from 1 through the player's sheets in order, ten to a
            // sheet in the order Forge's script lists them; 0 declines.
            int n = pick.get("n").getAsInt();
            if (n == 0) {
                return null;
            }
            Card sheet = player.getCardsIn(ZoneType.StickerSheets).get((n - 1) / 10);
            forge.game.card.sticker.Sticker wanted =
                    forge.game.card.sticker.StickerSheet.getStickers(sheet).get((n - 1) % 10);
            if (!options.contains(wanted)) {
                throw new StepFailed("Forge does not offer sticker " + ((n - 1) % 10) + " of " + sheet.getName()
                        + " for " + target.getName());
            }
            return wanted;
        }

        /**
         * The kind of counter Vellum chose, to remove ("you may remove a counter from another
         * target permanent or opponent") or to put ("put a flying, lifelink, or +1/+1 counter on it").
         */
        @Override
        public CounterType chooseCounterType(List<CounterType> options, SpellAbility sa, String prompt,
                Map<String, Object> params) {
            if (movesSome(sa)) {
                // Forge asks for the kinds in turn. The first asked about must give a counter.
                return options.stream().filter(kind -> moved(kind) > 0).findFirst().orElse(options.get(0));
            }
            JsonObject removed = run.takeFor(player, REMOVE_ONE);
            if (removed != null) {
                CounterType kind = CounterType.getType(removed.get("counter").getAsString());
                if (!options.contains(kind)) {
                    throw new StepFailed(kind + " counter among " + options);
                }
                return kind;
            }
            JsonObject pick = run.takeFor(player, "add-counter-kind");
            if (pick == null) {
                return super.chooseCounterType(options, sa, prompt, params);
            }
            String name = pick.get("name").getAsString();
            return options.stream().filter(option -> option.getName().equalsIgnoreCase(name)).findFirst()
                    .orElseThrow(() -> new StepFailed("counter " + name + " among " + options));
        }

        /** "Gains your choice of double strike or trample": the keyword Vellum chose. */
        @Override
        public String chooseKeywordForPump(List<String> options, SpellAbility sa, String prompt, Card tgtCard) {
            JsonObject pick = run.takeFor(player, "choose-keyword");
            if (pick == null) {
                return super.chooseKeywordForPump(options, sa, prompt, tgtCard);
            }
            String name = pick.get("name").getAsString();
            return options.stream().filter(option -> option.equalsIgnoreCase(name)).findFirst()
                    .orElseThrow(() -> new StepFailed("keyword " + name + " among " + options));
        }

        /**
         * Vellum's answers to "enlist" questions (CR 702.154a). Vellum asks once per enlist
         * attacker which creature to tap (or Done); Forge asks first which attackers enlist
         * (`enlistAttackers`) and then which creature to tap for each (`chooseCardsForCost`).
         */
        @Override
        public List<Card> enlistAttackers(List<Card> attackers) {
            List<Card> enlisted = new ArrayList<>();
            for (Card attacker : attackers) {
                JsonObject pick = run.takeFor(player, "enlist");
                if (pick == null) {
                    run.notes.add("unscripted: enlist " + attacker + " for p" + run.seat(player) + " (AI answered)");
                    return super.enlistAttackers(attackers);
                }
                if (!pick.get("pick").getAsString().equals("Done")) {
                    enlisted.add(attacker);
                    enlistPicks.add(pick);
                }
            }
            return enlisted;
        }

        /**
         * "Put a lore counter on target Saga you control or remove one from it": Forge asks it
         * yes to put, as Vellum does (purpose "put-or-remove-counter").
         */
        @Override
        public boolean chooseBinary(SpellAbility sa, String question, BinaryChoiceType kind, Map<String, Object> params) {
            if (kind == BinaryChoiceType.AddOrRemove) {
                JsonObject counter = run.takeFollowingFor(player, "put-or-remove-counter");
                if (counter != null) {
                    return counter.get("pick").getAsString().equals("Yes");
                }
            }
            return super.chooseBinary(sa, question, kind, params);
        }

        @Override
        public boolean chooseBinary(SpellAbility sa, String question, BinaryChoiceType kind, Boolean defaultVal) {
            if (kind == BinaryChoiceType.IncreaseOrDecrease && changingRoll) {
                JsonObject direction = run.takeFor(player, "die-direction");
                if (direction == null) {
                    throw new StepFailed("p" + run.seat(player) + " changes a roll where Vellum did not");
                }
                return direction.get("n").getAsInt() == 1;
            }
            if (kind == BinaryChoiceType.TapOrUntap && sa != null && sa.getApi() == ApiType.TapOrUntapAll) {
                JsonObject branch = run.takeFor(player, "one-of");
                if (branch != null) {
                    return branch.get("n").getAsInt() == 0;
                }
            }
            if (kind == BinaryChoiceType.HeadsOrTails) {
                // Replays Vellum's flip (CR 705.2): call heads, and the coin lands as Vellum's did.
                if (!run.scenario.has("flips")) {
                    throw new Unsupported("a coin flip, and the dump has no trace of Vellum's flips");
                }
                JsonObject flip = run.flips.poll();
                if (flip == null) {
                    throw new StepFailed("p" + run.seat(player) + " flips a coin Vellum did not flip");
                } else {
                    if (flip.get("player").getAsInt() != run.seat(player)) {
                        throw new StepFailed("p" + run.seat(player) + " flips a coin where Vellum's p" + flip.get("player") + " did");
                    }
                    run.random.force(flip.get("won").getAsBoolean());
                }
                return true;
            }
            // "Choose odd or even" (purpose "parity"), picked by its name; Forge asks it yes for odd.
            if (kind == BinaryChoiceType.OddsOrEvens) {
                JsonObject parity = run.takeFollowingFor(player, "parity");
                if (parity == null || !parity.has("name")) {
                    throw new StepFailed("p" + run.seat(player) + " chooses odd or even where Vellum did not");
                }
                return parity.get("name").getAsString().equals("Odd");
            }
            // "Choose left or right": Vellum's choice of a direction (purpose "direction"), picked by
            // its name, or of one of two effects, left the first.
            if (kind == BinaryChoiceType.LeftOrRight) {
                JsonObject named = run.takeFollowingFor(player, "direction");
                if (named != null && named.has("name")) {
                    return named.get("name").getAsString().equals("Left");
                }
                JsonObject direction = run.takeFollowingFor(player, "one-of");
                // With one opponent left both directions name them, and Vellum asks neither.
                if (direction == null && player.getGame().getPlayers().size() == 2) {
                    return true;
                }
                if (direction == null && run.peekPastAsserts() == null) {
                    // The script ends at this question, so the answer decides nothing it checks.
                    return super.chooseBinary(sa, question, kind, defaultVal);
                }
                if (direction == null) {
                    throw new StepFailed("p" + run.seat(player) + " chooses left or right where Vellum did not");
                }
                return direction.get("n").getAsInt() == 0;
            }
            // "Tap or untap target permanent": Vellum untaps a tapped target and taps another.
            if (kind == BinaryChoiceType.TapOrUntap && sa.getTargetCard() != null) {
                // Forge has no way to decline a "you may tap or untap" as it resolves, so a
                // no taps what is tapped already, or untaps what is untapped, which does nothing.
                // An optional trigger has already asked, and the next answer is another ability's.
                Trigger optional = sa.getRootAbility().getTrigger();
                if (optional == null || !optional.hasParam("OptionalDecider")) {
                    JsonObject may = run.takeFollowingFor(player, "may");
                    if (may != null && may.get("pick").getAsString().equals("No")) {
                        return sa.getTargetCard().isTapped();
                    }
                }
                return !sa.getTargetCard().isTapped();
            }
            if (kind == BinaryChoiceType.UntapOrLeaveTapped) {
                return untapsOptional(sa, question, kind, defaultVal);
            }
            return super.chooseBinary(sa, question, kind, defaultVal);
        }

        /** Whether Forge is changing a die that the script chose. */
        private boolean changingRoll;

        /** Where in Forge's list the results to reroll are, once the script's answers are taken. */
        private final Set<Integer> storedToReroll = new HashSet<>();
        private int storedAsked;
        private final Set<Card> rerolledStored = new HashSet<>();

        /**
         * Whether the next result stored on `host` is rerolled (Vellum's purpose
         * "reroll-stored-dice"). Forge asks yes or no of each, from the lowest result up. Vellum has
         * the player name the results by place, which run from the highest down until some are
         * rerolled in place or more are stored after them.
         */
        private boolean rerollsStored(Card host) {
            int stored = host.getStoredRolls().size();
            if (storedAsked == 0) {
                storedToReroll.clear();
                JsonObject pick = run.takeFor(player, "reroll-stored-dice");
                while (pick != null && pick.has("n")) {
                    if (rerolledStored.contains(host) || stored > ONE_ROLL_STORED) {
                        throw new Unsupported("the places of stored results that came from several rolls");
                    }
                    storedToReroll.add(stored - 1 - pick.get("n").getAsInt());
                    pick = run.takeFor(player, "reroll-stored-dice");
                }
                if (!storedToReroll.isEmpty()) {
                    rerolledStored.add(host);
                }
            }
            boolean rerolls = storedToReroll.contains(storedAsked);
            storedAsked = (storedAsked + 1) % stored;
            return rerolls;
        }

        /** The most results that one instruction stores. */
        private static final int ONE_ROLL_STORED = 5;

        /** Which roll is ignored (Vellum's purpose "ignore-die"), chosen from all that landed. */
        @Override
        public Integer chooseRollToIgnore(List<Integer> rolls) {
            JsonObject pick = run.takeFor(player, "ignore-die");
            if (pick == null) {
                throw new StepFailed("p" + run.seat(player) + " ignores a roll where Vellum had no choice");
            }
            return rollAmong(rolls, pick);
        }

        /**
         * The die whose result is changed (Vellum's purpose "adjust-die"), or none. Vellum first asks
         * which permanent to use where several can be paid for ("die-modifier"). Forge asks for the die,
         * and then has every such permanent change that one die.
         */
        @Override
        public Integer chooseRollToModify(List<Integer> rolls) {
            changingRoll = false;
            if (declinesRollChange()) {
                return null;
            }
            JsonObject pick = run.takeFor(player, "adjust-die");
            if (pick == null || !pick.has("n")) {
                return null;
            }
            changingRoll = true;
            return rollAmong(rolls, pick);
        }

        /** The permanent that the script pays to reroll dice with, or null outside a reroll. */
        private String rerollsWith;

        /** Whether Forge is asking for the mana of a reroll that the script chose. */
        private boolean rerolling;

        /**
         * The dice rolled again (Vellum's purpose "reroll-dice"), one answer each until the end. Where
         * several permanents can be paid for, Vellum asks which one first ("die-modifier"), and Forge
         * asks after the dice.
         */
        @Override
        public List<Integer> chooseDiceToReroll(List<Integer> rolls) {
            List<Integer> dice = new ArrayList<>();
            rerolling = false;
            rerollsWith = null;
            if (run.isAnswerFor(run.peekPastAsserts(), player, "die-modifier")) {
                JsonObject modifier = run.takeFor(player, "die-modifier");
                if (!modifier.has("card")) {
                    return dice;
                }
                rerollsWith = modifier.get("card").getAsString();
            }
            List<Integer> left = new ArrayList<>(rolls);
            rerollTaps = null;
            for (JsonObject pick = run.takeFor(player, "reroll-dice"); pick != null;
                    pick = run.takeFor(player, "reroll-dice")) {
                if (!pick.has("n")) {
                    if (pick.has("taps")) {
                        rerollTaps = pick.getAsJsonArray("taps");
                    }
                    break;
                }
                Integer roll = rollAmong(left, pick);
                left.remove(roll);
                dice.add(roll);
                if (pick.has("taps")) {
                    rerollTaps = pick.getAsJsonArray("taps");
                }
            }
            rerolling = !dice.isEmpty();
            return dice;
        }

        /**
         * The sources in `taps` that paid `cost`, which are the last ones: the trace of a resolution that
         * paused names every source tapped since it began, those of an earlier reroll included.
         */
        private static JsonArray lastTaps(JsonArray taps, Cost cost) {
            int paid = cost.getTotalMana().getCMC();
            if (taps == null || taps.size() <= paid) {
                return taps;
            }
            JsonArray last = new JsonArray();
            for (int i = taps.size() - paid; i < taps.size(); i++) {
                last.add(taps.get(i));
            }
            return last;
        }

        /** The mana sources Vellum tapped for the reroll, by name. */
        private JsonArray rerollTaps;

        /** Whether the answer to "die-modifier", if Vellum asked it here, takes no permanent. */
        private boolean declinesRollChange() {
            JsonObject modifier = run.takeFor(player, "die-modifier");
            return modifier != null && !modifier.has("card");
        }

        /**
         * The die whose result is exchanged with a base power or toughness (Vellum's purpose
         * "exchange-die"), or none.
         */
        @Override
        public RollDiceEffect.DieRollResult chooseRollToSwap(List<RollDiceEffect.DieRollResult> rolls) {
            if (declinesRollChange()) {
                return null;
            }
            JsonObject pick = run.takeFor(player, "exchange-die");
            if (pick == null) {
                throw new StepFailed("p" + run.seat(player) + " exchanges a roll where Vellum had no choice");
            }
            if (!pick.has("n")) {
                return null;
            }
            int result = pick.get("n").getAsInt();
            return rolls.stream().filter(roll -> roll.getModifiedValue() == result).findFirst()
                    .orElseThrow(() -> new StepFailed("a roll of " + result + " is not among the results"));
        }

        /** Which of the two is exchanged with the die (Vellum's purpose "exchange-base-stat"). */
        @Override
        public String chooseRollSwapValue(List<String> swapChoices, Integer currentResult, int power, int toughness) {
            JsonObject stat = run.takeFor(player, "exchange-base-stat");
            if (stat == null) {
                throw new StepFailed("p" + run.seat(player) + " exchanges a number where Vellum did not");
            }
            return swapChoices.get(stat.get("n").getAsInt());
        }

        private Integer rollAmong(List<Integer> rolls, JsonObject pick) {
            Integer roll = pick.get("n").getAsInt();
            if (!rolls.contains(roll)) {
                throw new StepFailed("a roll of " + roll + " is not among " + rolls);
            }
            return roll;
        }

        /**
         * Pays to change the die that {@link #chooseRollToModify} chose. Vellum has asked "die-direction"
         * next where the player pays. Past the first permanent, the script names the die again.
         */
        @Override
        public boolean payCostDuringRoll(Cost cost, SpellAbility sa) {
            if (rerolling) {
                rerolling = false;
                sa.setActivatingPlayer(player);
                // For a die that an ability's cost rolls, the activation's own taps made this mana too.
                if (player.getManaPool().totalMana() < cost.getTotalMana().getCMC()) {
                    floatTaps(sa, lastTaps(rerollTaps, cost), false);
                }
                CostPayment reroll = new CostPayment(cost, sa);
                return reroll.payComputerCosts(new AiCostDecision(player, sa, true));
            }
            if (!changingRoll) {
                return super.payCostDuringRoll(cost, sa);
            }
            if (!run.isAnswerFor(run.peekPastAsserts(), player, "die-direction")) {
                if (declinesRollChange() || !run.isAnswerFor(run.peekPastAsserts(), player, "adjust-die")
                        || !run.takeFor(player, "adjust-die").has("n")) {
                    // Forge offers the same permanent for this die until it is paid for.
                    throw new Unsupported("Forge has no way to leave a permanent out once a die is chosen");
                }
            }
            CostPayment payment = new CostPayment(cost, sa);
            sa.setActivatingPlayer(player);
            return payment.payComputerCosts(new AiCostDecision(player, sa, true));
        }

        /**
         * Which of the coins flipped for one flip is kept (Vellum's purpose "keep-flip"). The flip
         * was called heads ({@link #chooseBinary}), so heads is the coin that won it.
         */
        @Override
        public boolean chooseFlipResult(SpellAbility sa, Player flipper, boolean call) {
            JsonObject keep = run.takeFollowingFor(player, "keep-flip");
            if (keep == null) {
                throw new StepFailed("p" + run.seat(player) + " keeps a coin where Vellum had no choice");
            }
            return keep.get("pick").getAsString().equals("Yes");
        }

        /**
         * Vellum's answer to Forge's "Untap [card]?" for a permanent with "You may choose not to
         * untap [it] during your untap step". Vellum asks the active player once, before anything
         * untaps (CR 502.3): one pick of each permanent kept tapped, then the end, its purpose
         * "keep-tapped". Forge asks of each such permanent in turn. The picks are taken as Forge
         * asks about the first one in a turn, and each permanent untaps unless they name it. If
         * Vellum's script has no such answer, Forge's AI decides.
         */
        private boolean untapsOptional(SpellAbility sa, String question, BinaryChoiceType kind, Boolean defaultVal) {
            int turn = getGame().getPhaseHandler().getTurn();
            if (keptTappedTurn != turn) {
                JsonObject pick = run.takeFor(player, "keep-tapped");
                if (pick == null) {
                    run.notes.add("unscripted: " + question + " for p" + run.seat(player) + " (AI answered)");
                    return super.chooseBinary(sa, question, kind, defaultVal);
                }
                keptTappedTurn = turn;
                keptTapped = new ArrayList<>();
                while (pick != null && pick.has("card")) {
                    keptTapped.add(pick.get("card").getAsString());
                    pick = run.takeFollowingFor(player, "keep-tapped");
                }
            }
            Card card = sa.getHostCard();
            for (Iterator<String> names = keptTapped.iterator(); names.hasNext(); ) {
                if (Run.named(card, names.next())) {
                    names.remove();
                    return false;
                }
            }
            return true;
        }

        /**
         * Vellum's answer to a choice of a color (its purpose "color"), a number in the order
         * white, blue, black, red, green (CR 105.1), or a card type (its purpose "card-type"),
         * as the quality of a protection Forge offers among `choices`. Where artifacts are
         * offered beside the colors (its purpose "artifact-or-color"), they are named, or number 5.
         */
        @Override
        public String chooseProtectionType(SpellAbility sa, List<String> choices) {
            JsonObject pick = run.takeFollowingFor(player, "color");
            if (pick == null) {
                pick = run.takeFollowingFor(player, "artifact-or-color");
                if (pick != null && (!pick.has("n") || pick.get("n").getAsInt() == COLORS.length)) {
                    return choices.stream()
                            .filter(choice -> choice.equalsIgnoreCase("artifact"))
                            .findFirst()
                            .orElseThrow(() -> new StepFailed("protection from artifacts among " + choices));
                }
            }
            if (pick != null) {
                String color = COLORS[pick.get("n").getAsInt()];
                if (!choices.contains(color)) {
                    throw new StepFailed("protection from " + color + " among " + choices);
                }
                return color;
            }
            JsonObject type = run.takeFollowingFor(player, "card-type");
            if (type != null) {
                String named = type.get("name").getAsString();
                return choices.stream()
                        .filter(choice -> choice.equalsIgnoreCase(named))
                        .findFirst()
                        .orElseThrow(() -> new StepFailed(
                                "protection from " + named + " among " + choices));
            }
            return super.chooseProtectionType(sa, choices);
        }

        /**
         * Vellum's answer to a choice of a card name (its purpose "card-name"), as Pithing
         * Needle asks as it enters: the card's name, or for "another card", which stands for
         * every name no card of the game has, a name no scenario uses.
         */
        @Override
        public String chooseCardName(SpellAbility sa, Predicate<ICardFace> cpp, String valid, String message) {
            String name = scriptedCardName();
            return name != null ? name : super.chooseCardName(sa, cpp, valid, message);
        }

        @Override
        public String chooseCardName(SpellAbility sa, List<ICardFace> faces, String message) {
            String revealed = scriptedRevealedName(faces);
            String name = scriptedCardName();
            if (name == null) {
                name = revealed;
            }
            return name != null ? name : super.chooseCardName(sa, faces, message);
        }

        /**
         * The name of the revealed card Vellum's next answer picks, where a player names one of
         * the cards revealed (its purpose "choose"), as Alhammarret, High Arbiter asks. Forge
         * offers the names in place of the cards. Vellum asks for the half of a split card in a
         * second question, about a card name.
         */
        private String scriptedRevealedName(List<ICardFace> faces) {
            JsonObject pick = run.takeFollowingFor(player, "choose");
            if (pick == null || !pick.has("card")) {
                return null;
            }
            String card = pick.get("card").getAsString();
            for (ICardFace face : faces) {
                if (card.equals(face.getName()) || card.startsWith(face.getName() + " // ")) {
                    return face.getName();
                }
            }
            throw new StepFailed("naming " + card + " among the revealed cards");
        }

        /** The name Vellum's next answer chooses, if it answers a choice of a card name. */
        private String scriptedCardName() {
            JsonObject pick = run.takeFollowingFor(player, "card-name");
            if (pick == null) {
                // A choice among the cards of a kind ("card-name-of-kind") is asked in pages
                // when the catalog is long: each "Another card" opens the next page, so
                // follow the pages until one names a card or the last page says "another".
                pick = run.takeFollowingFor(player, "card-name-of-kind");
                while (pick != null && !pick.has("card")) {
                    JsonObject next = run.takeFollowingFor(player, "card-name-of-kind");
                    if (next == null) {
                        break;
                    }
                    pick = next;
                }
            }
            if (pick == null) {
                return null;
            }
            return pick.has("card") ? pick.get("card").getAsString() : ANOTHER_CARD;
        }

        /**
         * Forge asks once for a set. For "the color or colors of your choice", the exporter
         * already combined the answers. For a fixed number, read that many color picks.
         */
        @Override
        public forge.card.ColorSet chooseColors(String message, SpellAbility sa, int min, int max, forge.card.ColorSet options) {
            if (run.tappedColor != null) {
                // Written "W", as a payment's trace gives a color, which `fromNames` reads too.
                return forge.card.ColorSet.fromNames(List.of(run.tappedColor));
            }
            List<String> names = new ArrayList<>();
            JsonObject set = max > min ? run.takeFollowingFor(player, "color-set") : null;
            if (set != null) {
                for (JsonElement color : set.getAsJsonArray("colors")) {
                    names.add(COLORS[color.getAsInt()]);
                }
            } else {
                JsonObject pick = run.takeFollowingFor(player, "color");
                if (pick == null) {
                    // Forge sometimes asks for the color before making mana of that color.
                    pick = run.takeFollowingFor(player, "mana-color");
                }
                if (pick == null) {
                    return super.chooseColors(message, sa, min, max, options);
                }
                names.add(COLORS[pick.get("n").getAsInt()]);
                while (names.size() < min) {
                    JsonObject next = run.takeFollowingFor(player, "color");
                    if (next == null) {
                        throw new StepFailed("one color of " + min + " answered");
                    }
                    names.add(COLORS[next.get("n").getAsInt()]);
                }
            }
            forge.card.ColorSet chosen = forge.card.ColorSet.fromNames(names);
            if (set != null && (chosen.countColors() < min || chosen.countColors() > max)) {
                throw new StepFailed("number of colors " + chosen.countColors() + " outside " + min + " to " + max);
            }
            if (!options.hasAllColors(chosen.getColor())) {
                throw new StepFailed("color " + chosen + " among " + options);
            }
            return chosen;
        }

        /**
         * The kind of word of a text change, a color word or a basic land type, that Vellum's
         * coming "replace-word" answer names: Forge chooses it among the effect's two abilities
         * first, Vellum picks the word itself.
         */
        @Override
        public List<SpellAbility> chooseSpellAbilitiesForEffect(List<SpellAbility> spells, SpellAbility sa, String title, int num, Map<String, Object> params) {
            JsonObject word = run.peekFor(player, "replace-word");
            if (word != null && num == 1) {
                String kind = word.get("n").getAsInt() < 5 ? "ChangeColorWord" : "ChangeTypeWord";
                for (SpellAbility spell : spells) {
                    if (spell.hasParam(kind)) {
                        return List.of(spell);
                    }
                }
            }
            // "As this enters, choose two abilities from among ...": Vellum asks for one keyword
            // at a time, and Forge offers each pair as one option named by its two keywords.
            if (sa.getApi() == ApiType.GenericChoice && num == 1 && run.peekFor(player, "choose-keyword") != null) {
                List<String> names = new ArrayList<>();
                JsonObject keyword;
                while (names.size() < 2 && (keyword = run.takeFollowingFor(player, "choose-keyword")) != null) {
                    names.add(keyword.get("name").getAsString().toLowerCase(Locale.ROOT));
                }
                return List.of(spells.stream()
                        .filter(spell -> {
                            List<String> said = List.of(spell.getDescription().toLowerCase(Locale.ROOT).split(", "));
                            return said.size() == names.size() && said.containsAll(names);
                        })
                        .findFirst()
                        .orElseThrow(() -> new StepFailed("keywords " + names + " among " + spells)));
            }
            // "As this creature enters, it becomes your choice of ...": an ability for each form,
            // in the order the card says them.
            JsonObject form = run.takeFollowingFor(player, "form");
            if (form != null) {
                return List.of(spells.get(form.get("n").getAsInt()));
            }
            // "Create your choice of a Blood token, a Clue token, or a Food token": an ability named
            // by each token.
            JsonObject token = run.takeFollowingFor(player, "create-token-kind");
            if (token != null) {
                String chosen = token.get("name").getAsString();
                return List.of(spells.stream().filter(spell -> chosen.equals(spell.getDescription())).findFirst()
                        .orElseThrow(() -> new StepFailed("token " + chosen + " among " + spells)));
            }
            // "[Do this] or [do that]" (Vellum's purpose "one-of"), the effect by its place as
            // printed. Where only one can be done Vellum asks nothing, except for a villainous
            // choice, which offers both all the same (CR 701.55b).
            if (sa.getApi() == ApiType.GenericChoice || sa.getApi() == ApiType.VillainousChoice) {
                JsonObject parity = num == 1 && spells.size() == 2 ? run.takeFollowingFor(player, "parity") : null;
                if (parity != null && parity.has("name")) {
                    String chosen = parity.get("name").getAsString();
                    return List.of(spells.stream()
                            .filter(spell -> chosen.equals(spell.getDescription()))
                            .findFirst()
                            .orElseThrow(() -> new StepFailed("parity " + chosen + " among " + spells)));
                }
                JsonObject move = num == 1 && spells.size() == 2 ? run.takeFollowingFor(player, "move") : null;
                if (move != null) {
                    return List.of(spells.get("Yes".equals(move.get("pick").getAsString()) ? 0 : 1));
                }
                JsonObject branch = run.takeFollowingFor(player, "one-of");
                if (branch != null) {
                    List<SpellAbility> written = new ArrayList<>(sa.getAdditionalAbilityList("Choices"));
                    // Staff Room's script lists the counter before the turning face up, which the
                    // card says first.
                    if (sa.getHostCard().getOracleText().contains("turn that creature face up or ")) {
                        written.sort(Comparator.comparing(choice -> choice.getApi() != ApiType.SetState));
                    }
                    SpellAbility chosen = written.get(branch.get("n").getAsInt());
                    if (!spells.contains(chosen)) {
                        throw new StepFailed("effect " + branch + " among " + spells);
                    }
                    return List.of(chosen);
                }
                if (spells.size() == 1 && sa.getAdditionalAbilityList("Choices").stream()
                        .anyMatch(choice -> choice.getApi() == ApiType.UnlockDoor)) {
                    return List.copyOf(spells);
                }
            }
            // "That player may pay 10 life. If they do, ... Otherwise, ...": Forge's Bronze Tablet
            // has the player choose between an effect that loses the life, the other outcome and
            // conceding, where Vellum asks them yes or no.
            if (num == 1 && sa.getApi() == ApiType.GenericChoice
                    && spells.stream().anyMatch(spell -> spell.getApi() == ApiType.LoseLife)) {
                JsonObject pays = run.takeFollowingFor(player, "unless-pays-life");
                if (pays != null) {
                    boolean yes = pays.get("pick").getAsString().equals("Yes");
                    return List.of(spells.stream()
                            .filter(spell -> yes ? spell.getApi() == ApiType.LoseLife
                                    : spell.getApi() != ApiType.LoseLife && spell.getApi() != ApiType.LosesGame)
                            .findFirst().orElseThrow(() -> new StepFailed("paying life among " + spells)));
                }
            }
            // "As this enchantment enters, choose Sultai or Abzan", or "each player chooses war or
            // peace": an ability named by each word, which Forge may capitalize.
            JsonObject anchor = sa.hasParam("SetChosenMode") || sa.getApi() == ApiType.GenericChoice
                    ? run.takeFollowingFor(player, "anchor") : null;
            if (anchor != null) {
                String chosen = anchor.get("name").getAsString();
                return List.of(spells.stream().filter(spell -> chosen.equalsIgnoreCase(spell.getDescription())).findFirst()
                        .orElseThrow(() -> new StepFailed("anchor word " + chosen + " among " + spells)));
            }
            // "... unless its controller has you draw a card": Forge has the controller choose between
            // the return and the draw, where Vellum asks them whether you draw.
            if (spells.size() == 2 && sa.getHostCard().getOracleText().contains("unless its controller has you draw")) {
                JsonObject may = run.takeFor(player, "may");
                if (may != null) {
                    return List.of(spells.get(may.get("pick").getAsString().equals("Yes") ? 1 : 0));
                }
            }
            // "Target opponent may have you [do the first]. If they don't, [do the second]":
            // Forge has the opponent choose between the two, where Vellum asks them yes or no.
            if (spells.size() == 2 && sa.getHostCard().getOracleText().contains("may have you ")) {
                JsonObject may = run.takeFor(player, "may");
                if (may != null) {
                    return List.of(spells.get(may.get("pick").getAsString().equals("Yes") ? 0 : 1));
                }
            }
            // "You may discard a card or sacrifice a land": Vellum's answer is the place of a way
            // among those the text lists, or no way at all.
            JsonObject way = num == 1 && sa.getApi() == ApiType.GenericChoice
                    ? run.takeFor(player, "may-pay-either") : null;
            if (way != null) {
                if (!way.has("n")) {
                    payingUnless = way;
                    return List.of(spells.get(0));
                }
                // A script may list the ways in another order than the text, as Nimble Hobbit's does.
                String text = sa.getHostCard().getOracleText().toLowerCase(Locale.ROOT);
                List<SpellAbility> printed = new ArrayList<>(sa.getAdditionalAbilityList("Choices"));
                printed.sort(Comparator.comparingInt(choice -> {
                    String cost = choice.getParamOrDefault("UnlessCost", "");
                    String verb = cost.startsWith("Sac<") ? "sacrifice"
                            : cost.startsWith("Discard<") ? "discard" : "pay ";
                    return text.indexOf(verb);
                }));
                SpellAbility chosen = printed.get(way.get("n").getAsInt());
                if (!spells.contains(chosen)) {
                    throw new StepFailed("paying " + chosen + " among " + spells);
                }
                payingChosenWay = true;
                return List.of(chosen);
            }
            JsonObject givesUp = num == 1 ? givesUpNext() : null;
            if (givesUp != null) {
                String cost = givesUp.has("card") && givesPermanent(givesUp) ? "Sac<" : "Discard<";
                for (SpellAbility spell : spells) {
                    if (spell.getParamOrDefault("UnlessCost", "").startsWith(cost) || !givesUp.has("card")) {
                        payingUnless = givesUp;
                        return List.of(spell);
                    }
                }
                throw new StepFailed("giving up " + givesUp + " among " + spells);
            }
            return super.chooseSpellAbilitiesForEffect(spells, sa, title, num, params);
        }

        /** What this player gives up, or nothing without a card, for the unless cost Forge asks next. */
        private JsonObject payingUnless;
        /** Whether Vellum has already chosen to pay the unless cost Forge asks about next. */
        private boolean payingChosenWay;
        /** The step after which this player gave up no more, and with what answer. */
        private int refusedAt = -1;
        private JsonObject refusal;

        /**
         * Vellum's next pick for "unless they sacrifice a permanent or discard a card". Forge asks
         * first which of the two to do, then whether to pay it. For an effect that repeats this,
         * Vellum's one Done refuses every time that is left.
         */
        private JsonObject givesUpNext() {
            JsonObject pick = run.takeFor(player, "sacrifice-or-discard");
            if (pick == null) {
                return refusedAt == run.next ? refusal : null;
            }
            if (!pick.has("card")) {
                refusedAt = run.next;
                refusal = pick;
            }
            return pick;
        }

        /**
         * Whether the pick is of a permanent rather than a card in hand. A land with the name of a
         * card in hand is taken to be the card, since most such effects spare lands.
         */
        private boolean givesPermanent(JsonObject pick) {
            String name = pick.get("card").getAsString();
            boolean held = player.getCardsIn(ZoneType.Hand).stream().anyMatch(card -> Run.named(card, name));
            return player.getCardsIn(ZoneType.Battlefield).stream()
                    .anyMatch(card -> !(card.isLand() && held) && Run.named(card, name));
        }

        private boolean payUnless(Cost cost, SpellAbility sa, JsonObject pick) {
            if (!pick.has("card")) {
                return false;
            }
            return new CostPayment(cost, sa).payComputerCosts(new AiCostDecision(player, sa, true) {
                @Override
                public PaymentDecision visit(CostDiscard discard) {
                    int amount = Integer.parseInt(discard.getAmount());
                    if (amount == 1) {
                        return pay(ZoneType.Hand, discard.getType());
                    }
                    List<Card> left = new ArrayList<>(CardLists.getValidCards(player.getCardsIn(ZoneType.Hand),
                            discardTypes(discard), player, sa.getHostCard(), sa));
                    if (discard.getType().contains(SAME_NAME)) {
                        left.removeIf(card -> left.stream()
                                .noneMatch(other -> other != card && other.sharesNameWith(card)));
                    }
                    CardCollection chosen = new CardCollection();
                    JsonObject next = pick;
                    while (chosen.size() < amount) {
                        // Vellum asks nothing about the last card that can be chosen.
                        Card card = next == null ? left.get(0) : (Card) run.resolvePick(next, List.copyOf(left));
                        left.remove(card);
                        chosen.add(card);
                        if (discard.getType().contains(SAME_NAME)) {
                            left.removeIf(other -> !other.sharesNameWith(card));
                        }
                        next = chosen.size() < amount ? run.takeFor(player, "discard") : null;
                    }
                    return PaymentDecision.card(chosen);
                }

                @Override
                public PaymentDecision visit(CostSacrifice sacrifice) {
                    return pay(ZoneType.Battlefield, sacrifice.getType());
                }

                private PaymentDecision pay(ZoneType zone, String type) {
                    CardCollection candidates = CardLists.getValidCards(player.getCardsIn(zone),
                            type.split(";"), player, sa.getHostCard(), sa);
                    return PaymentDecision.card((Card) run.resolvePick(pick, List.copyOf(candidates)));
                }
            });
        }

        /** Vellum's word for a text change, the one it replaces and then the new one. */
        private String scriptedWord() {
            JsonObject pick = run.takeFollowingFor(player, "replace-word");
            if (pick == null) {
                pick = run.takeFollowingFor(player, "new-word");
            }
            return pick == null ? null : WORDS[pick.get("n").getAsInt()];
        }

        /** Vellum's color word for a text change, or its choice of a color or mana color. */
        @Override
        public byte chooseColor(String message, SpellAbility sa, forge.card.ColorSet colors) {
            if (sa != null && sa.getApi() == ApiType.ManaReflected && colors.countColors() == 1) {
                return super.chooseColor(message, sa, colors);
            }
            String word = scriptedWord();
            if (word == null) {
                JsonObject pick = run.takeFor(player, "resolving-mana-color");
                if (pick == null) {
                    pick = run.takeFollowingFor(player, "mana-color");
                }
                if (pick == null) {
                    pick = run.takeFollowingFor(player, "color");
                }
                if (pick == null) {
                    return super.chooseColor(message, sa, colors);
                }
                word = COLORS[pick.get("n").getAsInt()];
            }
            byte color = forge.card.MagicColor.fromName(word);
            if (!colors.hasAnyColor(color)) {
                throw new StepFailed("color word " + word + " among " + colors);
            }
            return color;
        }

        /**
         * Vellum's basic land type for a text change (purposes "replace-word", "new-word"), or
         * its answer to a choice of a creature type or a planeswalker type (its purposes
         * "creature-type" and "planeswalker-type", and "replace-creature-type" and
         * "new-creature-type" for a text change), the type by name. Vellum's "Another creature
         * type", one no card of the game has, is a Kithkin here, and its "Another planeswalker
         * type" an Estrid: no card a scenario uses is one.
         */
        @Override
        public String chooseSomeType(String kindOfType, SpellAbility sa, Collection<String> validTypes, boolean isOptional) {
            // "Choose land or nonland. An opponent guesses": Forge has the opponent name a kind,
            // where Vellum asks them yes or no to the chosen one.
            if (validTypes.size() == 2 && validTypes.contains("Land") && validTypes.contains("Nonland")) {
                JsonObject chosen = run.takeFollowingFor(player, "choose-land-or-nonland");
                if (chosen != null) {
                    return chosen.get("pick").getAsString().equals("Yes") ? "Land" : "Nonland";
                }
                JsonObject guess = run.takeFollowingFor(player, "guess-top-card-kind");
                if (guess != null) {
                    boolean land = sa.getHostCard().getChosenType().equals("Land");
                    return land == guess.get("pick").getAsString().equals("Yes") ? "Land" : "Nonland";
                }
            }
            // "Choose a letter": Vellum numbers the letters from 0 for A.
            JsonObject letter = run.takeFollowingFor(player, "choose-letter");
            if (letter != null) {
                return String.valueOf((char) ('A' + letter.get("n").getAsInt()));
            }
            if (Run.beholdsAType(sa) && run.announcedType != null) {
                return run.announcedType;
            }
            String word = scriptedWord();
            if (word != null) {
                if (!validTypes.contains(word)) {
                    throw new StepFailed("land type " + word + " among " + validTypes);
                }
                return word;
            }
            // Vellum's basic land type (purpose "basic-land-type"), nonbasic land type (purpose
            // "nonbasic-land-type"), any land type (purpose "land-type"), and card type (purpose
            // "card-type"), each picked by its name.
            JsonObject typePick = run.takeFollowingFor(player, "basic-land-type");
            if (typePick == null) {
                typePick = run.takeFollowingFor(player, "nonbasic-land-type");
            }
            if (typePick == null) {
                typePick = run.takeFollowingFor(player, "land-type");
            }
            if (typePick == null) {
                typePick = run.takeFollowingFor(player, "card-type");
            }
            if (typePick != null && typePick.has("name")) {
                String named = typePick.get("name").getAsString();
                if (!validTypes.contains(named) && named.equals("Kindred") && validTypes.contains("Tribal")) {
                    named = "Tribal";
                }
                if (!validTypes.contains(named)) {
                    throw new StepFailed("type " + named + " among " + validTypes.size() + " offered");
                }
                return named;
            }
            JsonObject pick = null;
            for (String purpose : new String[] {"creature-type", "planeswalker-type",
                    "replace-creature-type", "new-creature-type"}) {
                if (pick == null) {
                    pick = run.takeFollowingFor(player, purpose);
                }
            }
            if (pick == null || !pick.has("name")) {
                return super.chooseSomeType(kindOfType, sa, validTypes, isOptional);
            }
            String type = pick.get("name").getAsString();
            if (type.equals("Another creature type")) {
                type = "Kithkin";
            } else if (type.equals("Another planeswalker type")) {
                type = "Estrid";
            }
            if (!validTypes.contains(type)) {
                throw new StepFailed("type " + type + " among " + validTypes.size() + " offered");
            }
            return type;
        }

        /**
         * Vellum's answers to "damage-share": how much of a shield of an amount (Divine Deflection),
         * or of a redirection of one (Harm's Way), applies to the damage of one source to each thing.
         * Forge asks for all of the amounts at once. Vellum asks for each in the order of the
         * battlefield and then the player, but not for one that the others settle.
         */
        @Override
        public Map<GameEntity, Integer> divideShield(Card effectSource, Map<GameEntity, Integer> affected, int shieldAmount) {
            List<GameEntity> waiting = new ArrayList<>();
            for (Card card : getGame().getCardsIn(ZoneType.Battlefield)) {
                if (affected.containsKey(card)) {
                    waiting.add(card);
                }
            }
            for (GameEntity entity : affected.keySet()) {
                if (!waiting.contains(entity)) {
                    waiting.add(entity);
                }
            }
            int others = affected.values().stream().mapToInt(Integer::intValue).sum();
            int left = shieldAmount;
            Map<GameEntity, Integer> shares = new LinkedHashMap<>();
            for (GameEntity entity : waiting) {
                int damage = affected.get(entity);
                others -= damage;
                int most = Math.min(damage, left);
                int share = Math.min(Math.max(left - others, 0), most);
                if (share < most) {
                    JsonObject pick = run.takeFor(player, "damage-share");
                    if (pick != null) {
                        share = pick.get("n").getAsInt();
                    }
                }
                shares.put(entity, share);
                left -= share;
            }
            return shares;
        }

        /** The creature whose naming Forge asks next, after it asked whether to assign to one. */
        private JsonObject defenderChosen;

        /**
         * Vellum's answer to "assign-as-unblocked": whether a blocked creature that may assign
         * its combat damage as though it weren't blocked (Rhox) does, which Forge asks as an
         * alternative damage assignment before it divides the damage. And its answer to
         * "assign-divided", whether a creature that may divide its damage among the defending
         * player and their creatures (Butcher Orgg) does, which Forge asks in the same way.
         */
        @Override
        public boolean confirmStaticApplication(Card hostCard, PlayerActionConfirmMode mode, String message, String logic) {
            if (mode == PlayerActionConfirmMode.AlternativeDamageAssignment
                    && Integer.valueOf(getGame().getPhaseHandler().getTurn())
                            .equals(run.declinedUnblocked.get(run.seat(player)))) {
                return false;
            }
            if (mode == PlayerActionConfirmMode.AlternativeDamageAssignment
                    && run.isAnswerFor(run.peekPastAsserts(), player, "assign-as-unblocked")) {
                return yes(YES_NO, "assign " + hostCard + "'s damage as though it weren't blocked", false);
            }
            if (mode == PlayerActionConfirmMode.AlternativeDamageAssignment
                    && run.isAnswerFor(run.peekPastAsserts(), player, "assign-divided")) {
                return yes(YES_NO, "divide " + hostCard + "'s damage", false);
            }
            // "You may have it assign its combat damage to a creature defending player
            // controls" (Cunning Giant): the answer names the creature, or declines.
            if (mode == PlayerActionConfirmMode.AlternativeDamageAssignment
                    && run.isAnswerFor(run.peekPastAsserts(), player, "assign-to-defender")) {
                JsonObject pick = run.takeFor(player, "assign-to-defender");
                defenderChosen = pick.has("card") ? pick : null;
                return defenderChosen != null;
            }
            return super.confirmStaticApplication(hostCard, mode, message, logic);
        }

        @Override
        public boolean confirmAction(SpellAbility sa, PlayerActionConfirmMode mode, String message, List<String> options, Card cardToShow, Map<String, Object> params) {
            // "Draw up to four cards": the AI declines to draw at all from a short library, where
            // the script says how many.
            if (sa != null && sa.getApi() == ApiType.Draw && sa.hasParam("Upto")
                    && run.isAnswerFor(run.peekPastAsserts(), player, "choose-number")) {
                return true;
            }
            if (sa != null && mode == PlayerActionConfirmMode.ChangeZoneToAltDestination
                    && "Library".equals(sa.getParam("Destination"))
                    && "Library".equals(sa.getParam("DestinationAlternative"))) {
                JsonObject branch = run.takeFor(player, "one-of");
                if (branch != null) {
                    return branch.get("n").getAsInt() == 0;
                }
            }
            // "Do you want to change the targets of [entry]?", asked from the top of the stack.
            if (sa != null && retargetsAnyNumber(sa)) {
                if (entriesToRetarget.isEmpty()) {
                    return false;
                }
                if (message.contains(entriesToRetarget.get(0))) {
                    entriesToRetarget.remove(0);
                    return true;
                }
                if (entriesToRetarget.stream().anyMatch(message::contains)) {
                    throw new Unsupported("new targets for entries of the stack in another order than Forge's");
                }
                return false;
            }
            // "You may choose new targets for [entry]", of one entry: Vellum asks for each target,
            // which may be kept, and never whether to begin. Forge's AI would say no.
            if (sa != null && sa.getApi() == ApiType.ChangeTargets
                    && run.isAnswerFor(run.peekPastAsserts(), player, "retarget")) {
                return true;
            }
            // Forge's script makes damage divided on resolution optional where the card does not,
            // as Master of the Wild Hunt's, so it is always dealt.
            if (sa != null && sa.hasParam("DividerOnResolution")) {
                return true;
            }
            // "Reroll 5?", of each result stored on a permanent in turn.
            if (sa != null && sa.getApi() == ApiType.RollDice && sa.hasParam("RerollResults")) {
                return rerollsStored(sa.getHostCard());
            }
            // "Cancel this search?", after the script's player found nothing: asked again for
            // ever if refused.
            if (sa != null && mode == PlayerActionConfirmMode.ChangeZoneGeneral && sa == stoppedSearch) {
                return true;
            }
            // "You may search your library and/or graveyard": Forge asks of the library, then of the
            // graveyard, then whether to search at all. Vellum's one answer is 0 for the library, 1 for
            // the graveyard and 2 for both, and `takeSearchZone` takes it as the search begins.
            if (sa != null && sa.hasParam("OriginAlternative")
                    && run.isAnswerFor(run.peekPastAsserts(), player, "search-zone")) {
                int zone = run.peekPastAsserts().getAsJsonObject("pick").get("n").getAsInt();
                if (mode != PlayerActionConfirmMode.ChangeZoneFromAltSource) {
                    return true;
                }
                return zone != (message.contains("graveyard") ? 0 : 1);
            }
            // "If that land is a Plains, you may return that card to the battlefield instead":
            // Forge asks "Hand or Battlefield?", where yes is the hand, and Vellum asks whether
            // the card goes to the battlefield.
            if (sa != null && mode == PlayerActionConfirmMode.ChangeZoneToAltDestination
                    && "Hand".equals(sa.getParam("Destination"))
                    && "Battlefield".equals(sa.getParam("DestinationAlternative"))
                    && sa.getParamOrDefault("DestAltSVar", "").startsWith("TriggeredCard")) {
                return !yes(YES_NO, "confirm " + message, false);
            }
            // Cipher: Forge asks whether to encode the card and then on which creature, and Vellum
            // only which, so ending with none is the no.
            if (sa != null && sa.getApi() == ApiType.Encode) {
                if (run.isAnswerFor(run.peekPastAsserts(), player, "encode-creature")
                        && run.peekPastAsserts().getAsJsonObject("pick").has("card")) {
                    return true;
                }
                run.takeFor(player, "encode-creature");
                return false;
            }
            // "Do you want to copy it?" after the permanent is chosen: Vellum's pick of the
            // permanent (`copies`) already said yes.
            // "You may have it become a copy of that card" picks nothing, so Vellum asks it too.
            if (sa != null && sa.getApi() == ApiType.Clone) {
                return sa.hasParam("Choices") || !run.isAnswerFor(run.peekPastAsserts(), player, "may")
                        || yes(YES_NO, "confirm " + message, true);
            }
            // "You may exile a card from a graveyard": Forge asks whether to, then which card even
            // of one. Vellum's yes takes the only card there, so `movesOnlyCard` answers the second.
            if (sa != null && sa.getApi() == ApiType.ChangeZone
                    && run.isAnswerFor(run.peekPastAsserts(), player, "choose")) {
                boolean moves = yes(YES_NO, "confirm " + message, true);
                movesOnlyCard = moves ? sa : null;
                return moves;
            }
            // "Do you want to play [land]?": Forge plays a land an effect offers without a
            // spell to cast (`PlayEffect`), so Vellum's offer, a pick of the land or a pass,
            // is answered here.
            if (sa != null && sa.getApi() == ApiType.Play && cardToShow != null && cardToShow.isLand()) {
                JsonObject pick = run.take(player, Set.of("CastOffer", "YesNo"), "play " + cardToShow);
                if (pick != null) {
                    String kind = pick.get("pick").getAsString();
                    return !(kind.equals("Pass") || kind.equals("No") || kind.equals("Done"));
                }
            }
            // "Do you want to play [card] transformed?" (a defeated Siege) and discover's "cast
            // it or put it into your hand": Forge asks this before it casts the spell, where
            // Vellum's cast offer is one pick. A pass is the answer no; a cast is left for
            // `playSaFromPlayEffect`, which casts the spell.
            if (sa != null && (sa.getApi() == ApiType.Discover
                    || sa.getApi() == ApiType.Play && sa.hasParam("CastTransformed"))) {
                JsonObject head = run.peekPastAsserts();
                if (run.isAnswer(head, player, Set.of("CastOffer"))) {
                    String kind = head.getAsJsonObject("pick").get("pick").getAsString();
                    if (kind.equals("Pass") || kind.equals("Done")) {
                        run.take(player, Set.of("CastOffer"), "play " + cardToShow);
                        return false;
                    }
                    return true;
                }
            }
            // "Do you want to attach Bonesplitter to Beatrix?" of the one Equipment there is: Vellum
            // asks which of any number of Equipment, so a pick is a yes.
            if (sa != null && sa.getApi() == ApiType.Attach && anyNumberNext("attach-each")) {
                JsonObject pick = run.take(player, Set.of("ChooseUpTo"), "confirm " + message);
                return !pick.get("pick").getAsString().equals("Done");
            }
            // "Cancel Search? Up to 1 more card(s) can be selected": Forge asks one card at a
            // time and then whether to stop, where Vellum asks for one card after another and
            // takes a Done to stop. A Done of the same purpose as the last pick is that stop; a
            // card of that purpose is the next pick, and no answer left means stopping.
            if (message != null && message.startsWith("Cancel Search?") && lastPurpose != null) {
                JsonObject head = run.peekPastAsserts();
                if (run.isAnswerFor(head, player, lastPurpose) && run.isAnswer(head, player, Set.of("ChooseUpTo"))) {
                    if (head.getAsJsonObject("pick").get("pick").getAsString().equals("Done")) {
                        run.takeFollowing(player, Set.of("ChooseUpTo"));
                        return true;
                    }
                    return false;
                }
                return true;
            }
            // "Would you like to search your library?" and then each other zone of a search of a
            // library, a graveyard and a hand: Vellum's one answer says which (0 the library, 1 the
            // graveyard, 2 both, 3 the hand and graveyard, 4 all three). The search takes it
            // (`takeSearchZone`).
            if (mode == PlayerActionConfirmMode.ChangeZoneFromAltSource
                    && run.isAnswerFor(run.peekPastAsserts(), player, "search-zone")) {
                int zones = run.peekPastAsserts().getAsJsonObject("pick").get("n").getAsInt();
                if (message.startsWith("Would you like to search your library")) {
                    return zones != 1 && zones != 3;
                }
                return message.contains("hand") ? zones >= 3 : zones != 0;
            }
            return yes(YES_NO, "confirm " + message, super.confirmAction(sa, mode, message, options, cardToShow, params));
        }

        @Override
        public boolean willPutCardOnTop(Card c) {
            // A clash: each clashing player's top or bottom, a yes for the top as Vellum's prompt is.
            run.answerFirst(player, "top-or-bottom");
            return yes(YES_NO, "put " + c + " on top of the library", true);
        }

        /** The spells and abilities picked for new targets, by the name of each one's card. */
        private final List<String> entriesToRetarget = new ArrayList<>();

        /** Whether `sa` lets its controller choose new targets for any entry of the stack. */
        private static boolean retargetsAnyNumber(SpellAbility sa) {
            return sa.getApi() == ApiType.ChangeTargets
                    && sa.getParamOrDefault("Defined", "").startsWith("ValidStack");
        }

        /** Whether Vellum's next answer is a pick of any number of objects for `purpose`. */
        private boolean anyNumberNext(String purpose) {
            JsonObject head = run.peekPastAsserts();
            return run.isAnswerFor(head, player, purpose) && run.isAnswer(head, player, Set.of("ChooseUpTo"));
        }

        @Override
        public boolean confirmTrigger(WrappedAbility wrapper) {
            if (wrapper.isMandatory()) {
                return true;
            }
            // "You may sacrifice any number of other creatures": Forge asks whether to and then
            // which. Vellum asks one pick after another, so ending at the first is the no.
            if (anyNumberNext("sacrifice")) {
                if (!run.peekPastAsserts().getAsJsonObject("pick").get("pick").getAsString().equals("Done")) {
                    return true;
                }
                run.take(player, Set.of("ChooseUpTo"), "optional trigger " + wrapper);
                return false;
            }
            // "You may put a creature card from your hand onto the battlefield": Forge asks whether
            // to and then which card, and Vellum only which, so ending with none is the no.
            SpellAbility effect = wrapper.getWrappedAbility();
            if (anyNumberNext("remove-counters-among") && effect.getPayCosts() != null
                    && effect.getPayCosts().getCostParts().stream()
                            .anyMatch(part -> part instanceof CostRemoveAnyCounter && !part.payCostFromSource())) {
                if (run.peekPastAsserts().getAsJsonObject("pick").has("card")) {
                    return true;
                }
                run.takeFor(player, "remove-counters-among");
                return false;
            }
            if (anyNumberNext("look") && effect.getApi() == ApiType.ChooseCard
                    && "Hand".equals(effect.getParam("ChoiceZone"))
                    && run.peekPastAsserts().getAsJsonObject("pick").get("pick").getAsString().equals("Done")) {
                run.take(player, Set.of("ChooseUpTo"), "optional trigger " + wrapper);
                return false;
            }
            // "You may remove a counter from another target permanent or opponent": Vellum asks
            // which kind, and Done is the no.
            if (run.isAnswerFor(run.peekPastAsserts(), player, REMOVE_ONE)) {
                if (!run.peekPastAsserts().getAsJsonObject("pick").get("pick").getAsString().equals("Done")) {
                    return true;
                }
                run.takeFor(player, REMOVE_ONE);
                return false;
            }
            // "You may choose new targets for any number of other spells and/or abilities": Forge asks
            // whether to, and then of each entry of the stack. Vellum asks which entries, one pick
            // after another, so picking none is the no.
            if (retargetsAnyNumber(effect)) {
                entriesToRetarget.clear();
                while (anyNumberNext("choose")) {
                    JsonObject pick = run.take(player, Set.of("ChooseUpTo"), "optional trigger " + wrapper);
                    if (!pick.has("card")) {
                        break;
                    }
                    entriesToRetarget.add(pick.get("card").getAsString());
                }
                return !entriesToRetarget.isEmpty();
            }
            // Vellum asks how to forage, and whether to, in one question, taken as Forge pays.
            if (run.isAnswerFor(run.peekPastAsserts(), player, "forage")) {
                return true;
            }
            // The copy of an encoded card: Vellum asks once whether to cast it, taken as Forge
            // plays it, or declined at Pass.
            if (run.isAnswerFor(run.peekPastAsserts(), player, "cast-encoded-copy")) {
                if (run.peekPastAsserts().getAsJsonObject("pick").get("pick").getAsString().equals("Pass")) {
                    run.takeFor(player, "cast-encoded-copy");
                    return false;
                }
                return true;
            }
            boolean agreed = yes(YES_NO, "optional trigger " + wrapper, true);
            // "You may remove a counter from a creature or planeswalker you control": with one
            // counter to take, Vellum asks only whether to, and Forge's AI keeps its counters.
            JsonObject following = run.peekPastAsserts();
            if (agreed && effect.getPayCosts() != null
                    && (following == null || !Run.op(following).equals("answer"))) {
                Cost payment = effect.getPayCosts().copy();
                payment.getCostParts().replaceAll(part -> part instanceof CostRemoveAnyCounter counters
                        && !counters.payCostFromSource() ? run.new ScriptedCounters(counters, new ArrayDeque<>()) : part);
                effect.setPayCosts(payment);
            }
            return agreed;
        }

        /**
         * The mana sources Vellum tapped when its player agreed to pay a "may pay" trigger,
         * which Forge asks about before it pays the cost as the trigger resolves.
         */
        private JsonArray agreedTaps;

        @Override
        public void playSpellAbilityNoStack(SpellAbility ability, boolean canSetupTargets) {
            // "You may pay {G} up to three times" as a trigger resolves: Forge's AI
            // `ComputerUtilMana` overwrites `NumTimes` when `Announce` is set, so set the
            // scripted count and suppress `Announce` while it pays and resolves.
            String restoredAnnounce = null;
            if (ability.hasParam("Announce")) {
                JsonObject payUpTo = run.takeFor(player, "pay-up-to");
                if (payUpTo != null) {
                    restoredAnnounce = ability.getParam("Announce");
                    String varName = restoredAnnounce.split(",")[0].trim();
                    String value = "Number$" + payUpTo.get("n").getAsInt();
                    ability.setSVar(varName, value);
                    ability.getHostCard().setSVar(varName, value);
                    ability.getMapParams().remove("Announce");
                }
            }
            try {
            // "You may pay {X}" as a trigger resolves: Vellum's player chooses X as they pay.
            if (ability.getPayCosts() != null && ability.getPayCosts().hasXInAnyCostPart()) {
                JsonObject x = run.takeFollowing(player, Set.of("X"));
                // "Pay any amount of life" is a cost of X life, whose X Forge's AI takes from what was
                // set here instead of asking.
                JsonObject paid = x != null ? x : run.takeFollowingFor(player, "pay-any-life");
                if (paid != null) {
                    ability.setXManaCostPaid(paid.get("n").getAsInt());
                }
            } else if (ability.isTrigger() && ability.getTrigger().getSpawningAbility() == null
                    && ability.getTrigger().getMode() == TriggerType.ChangesZone
                    && "Battlefield".equals(ability.getTrigger().getParam("Destination"))) {
                // The X of "When this enters, each opponent mills X cards" is the spell's (CR 107.3m),
                // which Forge's rules read when the trigger has no X of its own. As the trigger goes
                // on the stack, `MillAi` gives it one: the mana its player has left.
                ability.setXManaCostPaid(null);
            }
            if (agreedTaps != null && ability.getPayCosts() != null && !ability.getPayCosts().getTotalMana().isZero()) {
                floatTaps(ability, agreedTaps, true);
                agreedTaps = null;
            }
            if (ability.getPayCosts() != null && run.isAnswerFor(run.peekPastAsserts(), player, "discard")) {
                Cost payment = ability.getPayCosts().copy();
                payment.getCostParts().replaceAll(part -> part instanceof CostDiscard discard
                        && "Card".equals(discard.getType()) && discard.getAbilityAmount(ability) == 1
                        ? run.new ScriptedDiscard(discard) : part);
                ability.setPayCosts(payment);
            }
            // "You may sacrifice three other nonland permanents. If you do, ...": Vellum asks for
            // them one pick at a time ("may-sacrifice"), and a first answer without a card
            // declines, so the ability does nothing.
            if (ability.getPayCosts() != null && run.isAnswerFor(run.peekPastAsserts(), player, "may-sacrifice")) {
                JsonObject pick = run.takeFor(player, "may-sacrifice");
                if (!pick.has("card")) {
                    return;
                }
                ArrayDeque<JsonObject> picks = new ArrayDeque<>();
                for (; pick != null; pick = run.takeFollowingFor(player, "may-sacrifice")) {
                    picks.add(pick);
                }
                Cost payment = ability.getPayCosts().copy();
                payment.getCostParts().replaceAll(part -> part instanceof CostSacrifice sac && !sac.payCostFromSource()
                        ? run.new ScriptedSacrifice(sac, picks) : part);
                ability.setPayCosts(payment);
            }
            scriptProcess(ability);
            // An optional counter payment picks the first source instead of confirming first.
            if (anyNumberNext("remove-counters-among") && ability.getPayCosts() != null
                    && ability.getPayCosts().getCostParts().stream()
                            .anyMatch(part -> part instanceof CostRemoveAnyCounter && !part.payCostFromSource())) {
                JsonObject first = run.takeFor(player, "remove-counters-among");
                if (!first.has("card")) {
                    return;
                }
                ArrayDeque<JsonObject> picks = new ArrayDeque<>();
                picks.add(first);
                for (JsonObject pick = run.takeFollowingFor(player, "remove-counters-among");
                        pick != null; pick = run.takeFollowingFor(player, "remove-counters-among")) {
                    picks.add(pick);
                }
                Cost payment = ability.getPayCosts().copy();
                payment.getCostParts().replaceAll(part -> part instanceof CostRemoveAnyCounter counters
                        && !counters.payCostFromSource() ? run.new ScriptedCounters(counters, picks) : part);
                ability.setPayCosts(payment);
            }
            // "You may sacrifice any number of other creatures. If you do, draw that many cards" is a
            // cost of the trigger in Forge, X creatures, and its AI chooses X. Vellum's picks say
            // which creatures, and how many.
            if (ability.getPayCosts() != null && ability.getPayCosts().hasXInAnyCostPart() && anyNumberNext("sacrifice")) {
                ArrayDeque<JsonObject> picks = new ArrayDeque<>();
                for (JsonObject pick = run.takeFor(player, "sacrifice");
                        pick != null && !pick.get("pick").getAsString().equals("Done");
                        pick = run.takeFollowingFor(player, "sacrifice")) {
                    picks.add(pick);
                }
                String count = String.valueOf(picks.size());
                ability.setXManaCostPaid(picks.size());
                Cost payment = ability.getPayCosts().copy();
                payment.getCostParts().replaceAll(part -> part instanceof CostSacrifice sac && !sac.payCostFromSource()
                        ? run.new ScriptedSacrifice(
                                new CostSacrifice(count, sac.getType(), sac.getTypeDescription()), picks)
                        : part);
                ability.setPayCosts(payment);
            }
            // "You may sacrifice an artifact or creature. If you do, ..." is a cost of the trigger
            // in Forge, whose AI picks what to sacrifice as it pays. Replay Vellum's choice.
            if (ability.getPayCosts() != null && run.isAnswerFor(run.peekPastAsserts(), player, "sacrifice")
                    && ability.getPayCosts().getCostParts().stream().anyMatch(part -> part instanceof CostSacrifice sac
                            && !sac.payCostFromSource() && Integer.valueOf(1).equals(sac.getAbilityAmount(ability)))) {
                ArrayDeque<JsonObject> picks = new ArrayDeque<>();
                picks.add(run.takeFor(player, "sacrifice"));
                Cost payment = ability.getPayCosts().copy();
                payment.getCostParts().replaceAll(part -> part instanceof CostSacrifice sac && !sac.payCostFromSource()
                        ? run.new ScriptedSacrifice(sac, picks) : part);
                ability.setPayCosts(payment);
            }
            // "You may forage" is a cost of the trigger too.
            if (ability.getPayCosts() != null
                    && ability.getPayCosts().getCostParts().stream().anyMatch(part -> part instanceof CostForage)) {
                ArrayDeque<JsonObject> picks = forageAnswer();
                if (picks != null && picks.isEmpty()) {
                    return;
                }
                if (picks != null) {
                    Cost payment = ability.getPayCosts().copy();
                    payment.getCostParts().replaceAll(part -> part instanceof CostForage ? run.new ScriptedForage(picks) : part);
                    ability.setPayCosts(payment);
                }
            }
            super.playSpellAbilityNoStack(ability, canSetupTargets);
            } finally {
                if (restoredAnnounce != null) {
                    ability.putParam("Announce", restoredAnnounce);
                }
            }
        }

        /**
         * Vellum's answer to a replacement effect's choice among optional ones (its purpose
         * "replace"), while Forge applies it: the card whose effect applies, or "" for none.
         * Forge picks one effect ([`chooseSingleReplacementEffect`]) and then asks whether to
         * apply it ([`confirmReplacementEffect`]), and after a no picks among the rest again,
         * so declining is a no to each of the `declining` effects it offers.
         */
        private String replacing;
        private int declining;

        @Override
        public ReplacementEffect chooseSingleReplacementEffect(List<ReplacementEffect> possibleReplacers) {
            // Which of several mandatory effects applies first, as Chains of Mephistopheles,
            // Notion Thief, or Furnace of Rath against a damage shield: Vellum asks it as a pick of
            // one card, with no way to decline. A Siege enters with two effects whose order changes
            // nothing, so Vellum's next answer is its protector instead. A land that enters tapped
            // and chooses a color as it enters, as Uncharted Haven, has two such effects as well,
            // and Vellum's next answer is the color, as is the type of one that chooses a basic land
            // type, as Thran Portal. Effects that each add a die and ignore the
            // lowest roll, as two Pixie Guides, do the same in any order, so Vellum never asks.
            if (replacing == null && possibleReplacers.size() > 1
                    && !run.isAnswerFor(run.peekPastAsserts(), player, "choose-player")
                    && !run.isAnswerFor(run.peekPastAsserts(), player, "color")
                    && !run.isAnswerFor(run.peekPastAsserts(), player, "basic-land-type")
                    && possibleReplacers.stream().anyMatch(re -> re.getMode() != ReplacementType.RollDice)
                    && possibleReplacers.stream().noneMatch(re -> re.hasParam("Optional"))) {
                JsonObject pick = run.take(player, Set.of("ChooseObject"), "replacement among " + possibleReplacers);
                if (pick != null && pick.has("card")) {
                    String first = pick.get("card").getAsString();
                    // A madness that another card's static ability gives is hosted by the card discarded, as
                    // its own is: Vellum names the giver for one and the card for the other.
                    for (ReplacementEffect re : possibleReplacers) {
                        if (re.isKeyword(Keyword.MADNESS) && re.getKeyword().getStatic() != null
                                && Run.named(re.getKeyword().getStatic().getHostCard(), first)) {
                            return re;
                        }
                    }
                    for (ReplacementEffect re : possibleReplacers) {
                        if (re.isKeyword(Keyword.MADNESS) && re.getKeyword().getStatic() == null
                                && Run.named(re.getHostCard(), first)) {
                            return re;
                        }
                    }
                    // The named card's own replacement, or that of an effect it made ("Kess,
                    // Dissident Mage's Effect"), goes before an effect whose source it is: Forge
                    // records the spell cast through Kess as the source of Kess's exile.
                    for (ReplacementEffect re : possibleReplacers) {
                        Card host = re.getHostCard();
                        if (Run.named(host, first) || host.getName().equals(first + "'s Effect")) {
                            return re;
                        }
                    }
                    for (ReplacementEffect re : possibleReplacers) {
                        // A shield a spell made is hosted by an effect card of that spell's.
                        Card source = re.getHostCard().getEffectSource();
                        if (source != null && Run.named(source, first)) {
                            return re;
                        }
                    }
                }
            }
            if (replacing == null) {
                for (ReplacementEffect re : possibleReplacers) {
                    Boolean copies = copies(re);
                    if (copies == null) {
                        continue;
                    }
                    replacing = copies ? re.getHostCard().getName() : "";
                    if (copies) {
                        return re;
                    }
                    break;
                }
            }
            if (replacing == null && possibleReplacers.stream().anyMatch(re -> re.hasParam("Optional"))) {
                JsonObject pick = run.take(player, Set.of("ChooseUpTo"), "replacement among " + possibleReplacers);
                if (pick != null) {
                    replacing = pick.has("card") ? pick.get("card").getAsString() : "";
                }
            }
            if (replacing != null && replacing.isEmpty()) {
                // A no to the optional effects leaves a mandatory one, if any, to apply first:
                // Vellum offers the optional ones again for whatever replaces the event.
                for (ReplacementEffect re : possibleReplacers) {
                    if (!re.hasParam("Optional")) {
                        replacing = null;
                        return re;
                    }
                }
                declining = possibleReplacers.size();
            } else if (replacing != null) {
                for (ReplacementEffect re : possibleReplacers) {
                    if (Run.named(re.getHostCard(), replacing)) {
                        return re;
                    }
                }
            }
            return super.chooseSingleReplacementEffect(possibleReplacers);
        }

        /**
         * For an optional replacement that has its permanent enter as a copy ("You may have this
         * creature enter as a copy of ..."), whether Vellum's script copies, or null for any other
         * effect or where the script does not say. Vellum asks one pick of the permanent to copy,
         * or none, where Forge asks whether to apply the effect and then which permanent: a pick
         * of a card applies the effect and is left for that choice; declining is taken here. The
         * same holds where tokens are made copies of a permanent chosen as they are created, and
         * where the permanent exchanges its text box with that of a chosen one as it enters.
         */
        private Boolean copies(ReplacementEffect re) {
            SpellAbility copy = re.getOverridingAbility();
            if (!re.hasParam("Optional") || copy == null
                    || (copy.getApi() != ApiType.Clone && !choosesCopied(copy) && !choosesExchanged(copy))) {
                return null;
            }
            JsonObject step = run.peekPastAsserts();
            if (!run.isAnswer(step, player, Set.of("ChooseUpTo"))) {
                return null;
            }
            if (step.getAsJsonObject("pick").has("card")) {
                return true;
            }
            run.take(player, Set.of("ChooseUpTo"), "copy " + re);
            return false;
        }

        /** Whether `sa` makes tokens copies of a permanent it has its player choose. */
        private static boolean choosesCopied(SpellAbility sa) {
            return sa.getApi() == ApiType.ReplaceToken && sa.hasParam("ValidChoices");
        }

        /** Whether `sa` has its player choose a permanent to exchange text boxes with. */
        private static boolean choosesExchanged(SpellAbility sa) {
            return sa.getApi() == ApiType.ChooseCard && sa.getSubAbility() != null
                    && sa.getSubAbility().getApi() == ApiType.ExchangeTextBox;
        }

        @Override
        public boolean confirmReplacementEffect(ReplacementEffect re, SpellAbility effectSA, GameEntity affected, String question) {
            if (replacing == null) {
                Boolean copies = copies(re);
                if (copies != null) {
                    return copies;
                }
            }
            if (replacing != null) {
                boolean apply = !replacing.isEmpty() && Run.named(re.getHostCard(), replacing);
                if (apply || --declining <= 0) {
                    replacing = null;
                }
                return apply;
            }
            return yes(YES_NO, "replacement " + question, super.confirmReplacementEffect(re, effectSA, affected, question));
        }

        /**
         * Vellum asks once how many counters to pay ("pay-any-counters"). Forge asks the number
         * first and then whether to pay that much energy as a cost of its own, which follows
         * from the number, so the energy cost after the number is paid without an answer.
         */
        private boolean payingChosenEnergy;

        /**
         * The creature harmonize taps (CR 702.180a), or none. Forge asks the power of the
         * creature to tap, then whether to tap one, then which; Vellum asks once which
         * creature ("tap-cost"), so that answer settles all three.
         */
        private Card harmonizeTap;

        private int harmonizePower() {
            JsonObject pick = run.takeFollowingFor(player, "tap-cost");
            harmonizeTap = pick == null || !pick.has("card")
                    ? null : (Card) run.resolvePick(pick, List.copyOf(player.getCreaturesInPlay()));
            return harmonizeTap == null ? 0 : harmonizeTap.getNetPower();
        }

        /** Whether `sa` divides counters among permanents it chooses as it resolves. */
        private boolean distributes(SpellAbility sa) {
            return sa != null && sa.getApi() == ApiType.PutCounter && sa.isDividedAsYouChoose()
                    && !sa.usesTargeting() && !run.shares.isEmpty();
        }

        /** Whether `sa` moves counters whose number of each kind Vellum chose. */
        private boolean movesSome(SpellAbility sa) {
            return sa != null && sa.getApi() == ApiType.MoveCounter && !run.moved.isEmpty();
        }

        private int moved(CounterType kind) {
            return run.moved.stream()
                    .filter(m -> !m.has("counter") || CounterType.getType(m.get("counter").getAsString()).equals(kind))
                    .mapToInt(m -> m.get("n").getAsInt()).sum();
        }

        @Override
        public Integer announceRequirements(SpellAbility ability, int min, int max, String announce) {
            if (ability != null && ability.getApi() == ApiType.BidLife) {
                JsonObject opening = run.takeFor(player, "bid-life");
                if (opening != null) {
                    run.scriptedAuction = ability;
                    return opening.get("n").getAsInt();
                }
            }
            // "Each player may pay any amount of mana": Forge starts with the controller, and
            // Vellum with the active player, as the ruling says. Forge then has each player pay
            // the number it announced.
            boolean eachPays = "amount of mana to pay".equals(announce);
            if (eachPays) {
                run.answerFirst(player, "pay-up-to");
            }
            JsonObject payUpTo = run.takeFor(player, "pay-up-to");
            if (payUpTo != null) {
                int amount = counters(payUpTo, min, max);
                if (eachPays) {
                    repeatedPayment = amount;
                }
                return amount;
            }
            return super.announceRequirements(ability, min, max, announce);
        }

        private int bidIncrease;

        @Override
        public boolean confirmBidAction(SpellAbility sa, PlayerActionConfirmMode mode, String message, int high, Player winner) {
            if (sa != run.scriptedAuction) {
                return super.confirmBidAction(sa, mode, message, high, winner);
            }
            // Forge also asks the high bidder and repeats the round after a raise. The
            // script visits only the other players, and records an absolute bid.
            JsonObject bid = player == winner ? null : run.takeFor(player, "bid-life");
            bidIncrease = bid == null ? 0 : bid.get("n").getAsInt() - high;
            return bidIncrease > 0;
        }

        @Override
        public int chooseNumber(SpellAbility sa, String title, int min, int max, Map<String, Object> params) {
            if (sa != null && sa.getApi() == ApiType.Vote) {
                return run.additionalVotes(player, max);
            }
            if (movesSome(sa)) {
                int amount = moved((CounterType) params.get("CounterType"));
                if (amount < min || amount > max) {
                    throw new StepFailed(amount + " counters outside " + min + ".." + max);
                }
                return amount;
            }
            if (distributes(sa)) {
                return run.shares.remove(0).get("count").getAsInt();
            }
            // "Put up to three lore counters on it": Forge asks for each permanent.
            JsonObject put = run.takeFor(player, "put-counters");
            if (put != null) {
                return counters(put, min, max);
            }
            JsonObject chosen = run.takeFollowingFor(player, "choose-number");
            if (chosen == null) {
                // Forge asks for read ahead's chapter as how many lore counters the Saga enters with.
                chosen = run.takeFollowingFor(player, "read-ahead");
            }
            if (chosen != null) {
                return counters(chosen, min, max);
            }
            JsonObject payUpTo = run.takeFor(player, "pay-up-to");
            return payUpTo == null ? super.chooseNumber(sa, title, min, max, params)
                    : counters(payUpTo, min, max);
        }

        /** The scripted number of counters, which Forge must allow. */
        private int counters(JsonObject pick, int min, int max) {
            long amount = pick.get("n").getAsLong();
            if (amount < min || amount > max) {
                throw new StepFailed(amount + " counters outside " + min + ".." + max);
            }
            return (int) amount;
        }

        /**
         * A number chosen in secret among those left, and then the opponent's guess of it, or one of
         * the results of dice ("roll two d12 and choose one result").
         */
        @Override
        public int chooseNumber(SpellAbility sa, String title, List<Integer> values, Player relatedPlayer) {
            // With one number left, Vellum asks neither player.
            if (values.size() == 1) {
                return values.get(0);
            }
            JsonObject chosen = run.takeFollowingFor(player,
                    sa != null && sa.hasParam("ChosenSVar") ? "one-of" : "choose-number");
            if (chosen == null) {
                return super.chooseNumber(sa, title, values, relatedPlayer);
            }
            int number = chosen.get("n").getAsInt();
            if (!values.contains(number)) {
                throw new StepFailed(number + " is not among " + values);
            }
            return number;
        }

        /** Whether the number `sa` asks for is how many cards its next step discards. */
        private boolean discardsChosenNumber(SpellAbility sa) {
            SpellAbility next = sa.getSubAbility();
            return next != null && next.getApi() == ApiType.Discard && next.hasParam("NumCards")
                    && "Count$ChosenNumber".equals(sa.getSVar(next.getParam("NumCards")));
        }

        @Override
        public int chooseNumber(SpellAbility sa, String title, int min, int max) {
            if (sa != null && sa.getApi() == ApiType.BidLife && bidIncrease > 0) {
                int increase = bidIncrease;
                bidIncrease = 0;
                if (increase < min || increase > max) {
                    throw new Unsupported("Forge cannot raise a life bid by " + increase);
                }
                return increase;
            }
            if (sa != null && sa.isHarmonize()) {
                return harmonizePower();
            }
            if (min == 0 && "number of cards in your graveyard to exile".equals(title)) {
                var picks = pickMany(List.copyOf(player.getCardsIn(ZoneType.Graveyard)), min, max,
                        title, Set.of("ChooseUpTo"), Set.of("ChooseUpTo"));
                countedGraveyardPicks = picks == null ? List.of() : picks;
                return countedGraveyardPicks.size();
            }
            if (sa != null && sa.getApi() == ApiType.ChooseNumber
                    && run.isAnswerFor(run.peekPastAsserts(), player, "repeat")) {
                return run.repetitions(player);
            }
            if (sa != null && sa.getApi() == ApiType.ChooseNumber && discardsChosenNumber(sa)
                    && !run.isAnswerFor(run.peekPastAsserts(), player, "choose-number")) {
                // "May discard up to three cards": Forge asks how many and then which, and
                // Vellum asks only which.
                return run.discardPicks(player, max, player.getCardsIn(ZoneType.Hand).size());
            }
            JsonObject chosen = run.takeFollowingFor(player, "choose-number");
            if (chosen == null && sa != null && sa.getApi() == ApiType.ChooseNumber && sa.hasParam("Secretly")) {
                // "You and target opponent each secretly choose 1, 2, or 3": the number itself is
                // the answer. Vellum asks in turn order, and Forge the target first.
                run.answerFirst(player, "one-of");
                chosen = run.takeFollowingFor(player, "one-of");
            }
            if (chosen != null) {
                return counters(chosen, min, max);
            }
            JsonObject payUpTo = run.takeFor(player, "pay-up-to");
            if (payUpTo != null) {
                return counters(payUpTo, min, max);
            }
            JsonObject pick = run.takeFor(player, "pay-any-counters");
            if (pick == null && min < max) {
                return super.chooseNumber(sa, title, min, max);
            }
            // With nothing to choose between, Vellum asks nothing.
            int amount = pick == null ? min : counters(pick, min, max);
            payingChosenEnergy = true;
            return amount;
        }

        @Override
        public forge.card.ICardFace chooseSingleCardFace(SpellAbility sa, List<forge.card.ICardFace> faces, String title) {
            JsonObject pick = run.takeFollowingFor(player, "dungeon");
            if (pick == null) {
                return super.chooseSingleCardFace(sa, faces, title);
            }
            String name = pick.get("name").getAsString();
            return faces.stream().filter(face -> face.getName().equals(name)).findFirst()
                    .orElseThrow(() -> new StepFailed("dungeon " + name + " among " + faces));
        }

        /**
         * The door a resolving effect unlocks or locks (`UnlockDoorEffect`), by the name of its
         * half: Vellum's answer of purpose "door". Forge asks even with one door to choose.
         */
        @Override
        public CardState chooseSingleCardState(SpellAbility sa, List<CardState> states, String title, Map<String, Object> params) {
            JsonObject pick = run.takeFollowingFor(player, "door");
            if (pick == null) {
                return states.size() == 1 ? states.get(0) : super.chooseSingleCardState(sa, states, title, params);
            }
            String door = pick.get("door").getAsString();
            return states.stream().filter(state -> door.equals(state.getName())).findFirst()
                    .orElseThrow(() -> new StepFailed("door " + door + " among " + states));
        }

        /**
         * How many times {1} the player pays for the price just chosen
         * ({@link #chooseSingleSpellForEffect}), none to decline it.
         */
        private Integer repeatedPayment;

        @Override
        public SpellAbility chooseSingleSpellForEffect(List<SpellAbility> options, SpellAbility sa, String title, Map<String, Object> params) {
            // "Its controller may pay {1} or {2}": Forge has the player choose between the two
            // prices, and then asks whether to pay the one chosen. Vellum asks once how many times
            // {1} is paid.
            JsonObject payUpTo = run.takeFor(player, "pay-up-to");
            if (payUpTo != null) {
                int times = payUpTo.get("n").getAsInt();
                repeatedPayment = times;
                return times == 0 ? options.get(0) : options.stream()
                        .filter(option -> option.getDescription().contains("pay {" + times + "}")).findFirst()
                        .orElseThrow(() -> new StepFailed("a payment of {" + times + "} among " + options));
            }
            // "Choose artifact or enchantment" is a choice of two effects, each described by the
            // card type it reads (Vellum's purpose "card-type").
            JsonObject type = run.takeFollowingFor(player, "card-type");
            if (type != null) {
                String named = type.get("name").getAsString();
                return options.stream().filter(option -> named.equals(option.getDescription().trim())).findFirst()
                        .orElseThrow(() -> new StepFailed("card type " + named + " among " + options));
            }
            // "For each player, choose friend or foe" (Vellum's purpose "one-of"): the effect by its
            // place among those the card lists, asked about each player in turn order.
            JsonObject group = sa.getApi() == ApiType.AssignGroup ? run.takeFollowingFor(player, "one-of") : null;
            if (group != null) {
                return options.get(group.get("n").getAsInt());
            }
            // "Each player may exile their hand": Forge has each player choose between two effects,
            // doing it and not, where Vellum asks yes or no.
            JsonObject may = options.size() == 2 ? run.takeFollowingFor(player, "may") : null;
            if (may != null) {
                return options.get("Yes".equals(may.get("pick").getAsString()) ? 0 : 1);
            }
            JsonObject move = options.size() == 2 ? run.takeFollowingFor(player, "move") : null;
            if (move != null) {
                return options.get("Yes".equals(move.get("pick").getAsString()) ? 0 : 1);
            }
            JsonObject guessMv = options.size() == 2 ? run.takeFollowingFor(player, "guess-mana-value") : null;
            if (guessMv != null) {
                return options.get(guessMv.get("n").getAsInt() == 0 ? 0 : 1);
            }
            JsonObject pick = run.takeFollowingFor(player, "room");
            if (pick == null) {
                return super.chooseSingleSpellForEffect(options, sa, title, params);
            }
            String name = pick.get("name").getAsString();
            return options.stream().filter(option -> name.equals(option.getParam("RoomName"))).findFirst()
                    .orElseThrow(() -> new StepFailed("room " + name + " among " + options));
        }

        /**
         * "Starting with you, each player votes for past or present" (Vellum's purpose "vote"):
         * the option by its place among those the card lists, which Forge gives in that order. Or
         * a permanent or a player to vote for.
         */
        @Override
        public Object vote(SpellAbility sa, String prompt, List<Object> options,
                ListMultimap<Object, Player> votes, Player forPlayer, boolean optional) {
            // "Each player votes for a nonland permanent you don't control" (its purpose "choose"): the
            // permanent by its name, and one that has a vote before its twin. Or abstention ("Done")
            // when the vote is optional ("up to one creature").
            JsonObject object = run.takeFollowingFor(player, "choose");
            if (object != null && object.has("pick") && "Done".equals(object.get("pick").getAsString())) {
                if (!optional) {
                    throw new StepFailed("abstained from a mandatory vote among " + options);
                }
                return null;
            }
            if (object != null && object.has("card")) {
                String name = object.get("card").getAsString();
                return java.util.stream.Stream.concat(votes.keySet().stream(), options.stream())
                        .filter(option -> option instanceof Card card && Run.named(card, name))
                        .findFirst()
                        .orElseThrow(() -> new StepFailed("vote for " + name + " among " + options));
            }
            // "Each player secretly votes for another player" (its purpose "choose-player"): the
            // player by their seat. Vellum asks nothing where there is one player to vote for.
            if (!options.isEmpty() && options.get(0) instanceof Player) {
                JsonObject votedFor = options.size() > 1 ? run.takeFollowingFor(player, "choose-player") : null;
                if (votedFor == null) {
                    return options.size() == 1 ? options.get(0)
                            : super.vote(sa, prompt, options, votes, forPlayer, optional);
                }
                Player chosen = run.game.getRegisteredPlayers().get(votedFor.get("player").getAsInt());
                if (!options.contains(chosen)) {
                    throw new StepFailed("vote for " + chosen + " among " + options);
                }
                return chosen;
            }
            JsonObject pick = run.takeFollowingFor(player, "vote");
            if (pick == null) {
                return super.vote(sa, prompt, options, votes, forPlayer, optional);
            }
            if (!pick.has("n")) {
                // The voter declines an additional vote.
                if (!optional) {
                    throw new StepFailed("no vote where Forge needs one among " + options);
                }
                return null;
            }
            int place = pick.get("n").getAsInt();
            if (place >= options.size()) {
                throw new StepFailed("vote " + place + " among " + options);
            }
            return options.get(place);
        }

        /**
         * The sector a creature is assigned to, or the one an effect acts on when no creature is
         * given (Vellum's purpose "sector"). Vellum numbers the sectors in the order Forge lists
         * them. Both ask about one player's creatures in the order they entered.
         */
        @Override
        public String chooseSector(Card assignee, String ai, List<String> sectors) {
            JsonObject pick = run.takeFollowingFor(player, "sector");
            if (pick == null) {
                throw new StepFailed("no scripted sector for "
                        + (assignee == null ? "the effect" : assignee.getName()));
            }
            return sectors.get(pick.get("n").getAsInt());
        }

        /**
         * "You may tap two untapped creatures and/or Treasures you control": Forge's AI decides
         * whether to pay and with what. Vellum asks for the permanents one at a time
         * ("tap-cost"), and a first answer without a card declines. Empty with no such answer.
         */
        private Optional<Boolean> tapToPay(Cost cost, CostTapType tap, SpellAbility sa) {
            JsonObject pick = run.takeFor(player, "tap-cost");
            if (pick == null) {
                return Optional.empty();
            }
            if (!pick.has("card")) {
                return Optional.of(false);
            }
            ArrayDeque<JsonObject> picks = new ArrayDeque<>();
            for (int left = tap.getAbilityAmount(sa); left > 0 && pick != null; left--) {
                picks.add(pick);
                pick = left > 1 ? run.takeFollowingFor(player, "tap-cost") : null;
            }
            Cost scripted = cost.copy();
            scripted.getCostParts().set(0, run.new ScriptedTapType(tap, picks));
            return Optional.of(new CostPayment(scripted, sa).payComputerCosts(new AiCostDecision(player, sa, true)));
        }

        /**
         * "You may forage": Vellum asks which way ("forage"), 0 to exile three cards and 1 to
         * sacrifice a Food, and then for each object where there is a choice. The objects it
         * took, none of them where it declined, or null with no such answer.
         */
        private ArrayDeque<JsonObject> forageAnswer() {
            JsonObject way = run.takeFor(player, "forage");
            if (way == null) {
                return null;
            }
            ArrayDeque<JsonObject> picks = new ArrayDeque<>();
            if (!way.has("n")) {
                return picks;
            }
            boolean food = way.get("n").getAsInt() == 1;
            for (int left = food ? 1 : 3; left > 0; left--) {
                JsonObject pick = run.takeFollowingFor(player, food ? "sacrifice" : "exile-cost");
                if (pick == null) {
                    // Vellum took the only objects there were, or some of several alike.
                    List<Card> cards = List.copyOf(food
                            ? CardLists.filter(player.getCardsIn(ZoneType.Battlefield), CardPredicates.isType("Food"))
                            : player.getCardsIn(ZoneType.Graveyard));
                    pick = new JsonObject();
                    pick.addProperty("pick", "Card");
                    pick.addProperty("card", cards.get(left - 1).getName());
                }
                picks.add(pick);
            }
            return picks;
        }

        /**
         * What a cost says. Forge fails to print a payment of energy whose amount is a script
         * variable other than X, such as Volatile Stormdrake's.
         */
        private static String words(Cost cost) {
            try {
                return cost.toString();
            } catch (NumberFormatException named) {
                return "an amount of energy";
            }
        }

        @Override
        public boolean payCostToPreventEffect(Cost cost, SpellAbility sa, boolean alreadyPaid, FCollectionView<Player> allPayers) {
            if (payingChosenEnergy && cost.getCostParts().stream().allMatch(part -> part instanceof CostPayEnergy)) {
                payingChosenEnergy = false;
                CostPayment pay = new CostPayment(cost, sa);
                return pay.payComputerCosts(new AiCostDecision(player, sa, true));
            }
            // "Each player sacrifices a permanent unless they discard a card" has one thing to give up,
            // so Forge asks only whether to pay it.
            if (payingUnless == null && cost.getCostParts().size() == 1
                    && cost.getCostParts().get(0) instanceof CostDiscard
                    && run.isAnswerFor(run.peekPastAsserts(), player, "sacrifice-or-discard")) {
                payingUnless = givesUpNext();
            }
            if (payingUnless != null) {
                JsonObject pick = payingUnless;
                payingUnless = null;
                return payUnless(cost, sa, pick);
            }
            if (repeatedPayment != null) {
                boolean pays = repeatedPayment > 0;
                repeatedPayment = null;
                return pays && new CostPayment(cost, sa).payComputerCosts(new AiCostDecision(player, sa, true));
            }
            boolean chosenWay = payingChosenWay;
            payingChosenWay = false;
            if (!ComputerUtilCost.canPayCost(cost, sa, player, true)) {
                return false;
            }
            // The graveyard picker answers whether to pay and which card pays together.
            if (cost.getCostParts().size() == 1 && cost.getCostParts().get(0) instanceof CostExile exile
                    && exile.getFrom().equals(List.of(ZoneType.Graveyard)) && !exile.payCostFromSource()) {
                JsonObject pick = run.takeFor(player, "unless-exile");
                if (pick != null) {
                    if (!pick.has("card")) {
                        return false;
                    }
                    Cost payment = cost.copy();
                    payment.getCostParts().set(0, run.new ScriptedExile(exile, new ArrayDeque<>(List.of(pick))));
                    return new CostPayment(payment, sa).payComputerCosts(new AiCostDecision(player, sa, true));
                }
            }
            // "You may reveal an Island or Mountain card from your hand. If you don't, this land
            // enters tapped." is an unless cost in Forge: Vellum answers it with the card shown,
            // or with Done.
            if (cost.getCostParts().size() == 1 && cost.getCostParts().get(0) instanceof CostReveal
                    && run.isAnswerFor(run.peekPastAsserts(), player, "reveal-for-mana")) {
                if (!run.takeFor(player, "reveal-for-mana").has("card")) {
                    return false;
                }
                return new CostPayment(cost, sa).payComputerCosts(new AiCostDecision(player, sa, true));
            }
            if (cost.getCostParts().size() == 1 && cost.getCostParts().get(0) instanceof CostTapType tap
                    && !tap.payCostFromSource()) {
                Optional<Boolean> paid = tapToPay(cost, tap, sa);
                if (paid.isPresent()) {
                    return paid.get();
                }
            }
            // "Target opponent may sacrifice two permanents. If they don't, ...": Vellum asks for
            // them one pick at a time, and a first answer without a card declines.
            if (!chosenWay && cost.getCostParts().size() == 1
                    && cost.getCostParts().get(0) instanceof CostSacrifice sacrifice
                    && run.isAnswerFor(run.peekPastAsserts(), player, "may-sacrifice")) {
                JsonObject pick = run.takeFor(player, "may-sacrifice");
                if (!pick.has("card")) {
                    return false;
                }
                ArrayDeque<JsonObject> picks = new ArrayDeque<>();
                for (; pick != null; pick = run.takeFollowingFor(player, "may-sacrifice")) {
                    picks.add(pick);
                }
                Cost payment = cost.copy();
                payment.getCostParts().set(0, run.new ScriptedSacrifice(sacrifice, picks));
                boolean paid = new CostPayment(payment, sa).payComputerCosts(new AiCostDecision(player, sa, true));
                // The choice to copy comes after the sacrifice has already been paid.
                if (paid && sa.getApi() == ApiType.CopySpellAbility
                        && run.isAnswerFor(run.peekPastAsserts(), player, "may")) {
                    sa.getMapParams().put("Optional", "True");
                }
                return paid;
            }
            if (!chosenWay) {
                JsonObject pick = run.take(player, YES_NO, "pay " + words(cost) + " for " + sa);
                if (pick == null) {
                    return super.payCostToPreventEffect(cost, sa, alreadyPaid, allPayers);
                }
                if (!pick.get("pick").getAsString().equals("Yes")) {
                    return false;
                }
                if (pick.has("taps")) {
                    floatTaps(sa, pick.getAsJsonArray("taps"), true);
                }
            }
            if (cost.getCostParts().size() == 1 && cost.getCostParts().get(0) instanceof CostSacrifice sacrifice) {
                JsonObject permanent = run.takeFollowingFor(player, "sacrifice");
                if (permanent != null) {
                    // "Sacrifice three nonland permanents" is asked one pick at a time.
                    ArrayDeque<JsonObject> picks = new ArrayDeque<>();
                    for (int left = sacrifice.getAbilityAmount(sa); permanent != null; permanent =
                            --left > 0 ? run.takeFollowingFor(player, "sacrifice") : null) {
                        picks.add(permanent);
                    }
                    cost = cost.copy();
                    cost.getCostParts().set(0, run.new ScriptedSacrifice(sacrifice, picks));
                }
            }
            // "Sacrifice it unless you exile a card from your graveyard": Forge's AI would choose
            // the card, or keep it and lose the permanent.
            if (cost.getCostParts().size() == 1 && cost.getCostParts().get(0) instanceof CostExile exile
                    && !exile.payCostFromSource()) {
                JsonObject card = run.takeFollowingFor(player, "choose");
                if (card != null) {
                    cost = cost.copy();
                    cost.getCostParts().set(0, run.new ScriptedExile(exile, new ArrayDeque<>(List.of(card))));
                }
            }
            CostPayment pay = new CostPayment(cost, sa);
            return pay.payComputerCosts(new AiCostDecision(player, sa, true) {
                @Override
                public PaymentDecision visit(CostDiscard discard) {
                    // The AI picks the card while paying the cost, without asking the controller.
                    // Replay Vellum's choices when it asked which cards to discard, one pick at a
                    // time. It asks nothing for the last cards when all that are left must go.
                    Integer amount = discard.getAbilityAmount(sa);
                    JsonObject chosen = run.takeFor(player, "discard");
                    if (chosen == null) {
                        return super.visit(discard);
                    }
                    CardCollection candidates = CardLists.getValidCards(player.getCardsIn(ZoneType.Hand),
                            discard.getType().split(";"), player, sa.getHostCard(), sa);
                    CardCollection discarded = new CardCollection();
                    for (int left = amount; chosen != null;
                            chosen = --left > 0 ? run.takeFollowingFor(player, "discard") : null) {
                        Card card = (Card) run.resolvePick(chosen, List.copyOf(candidates));
                        candidates.remove(card);
                        discarded.add(card);
                    }
                    if (discarded.size() + candidates.size() == amount) {
                        discarded.addAll(candidates);
                    }
                    return discarded.size() == amount ? PaymentDecision.card(discarded) : super.visit(discard);
                }

                @Override
                public PaymentDecision visit(CostPutCardToLib put) {
                    // "Unless they put a card from their hand on top of their library": the AI
                    // picks the card without asking. Vellum asks nothing about the only card.
                    JsonObject chosen = run.takeFor(player, "discard");
                    if (chosen == null) {
                        return super.visit(put);
                    }
                    CardCollection candidates = CardLists.getValidCards(player.getCardsIn(ZoneType.Hand),
                            put.getType().split(";"), player, sa.getHostCard(), sa);
                    return PaymentDecision.card((Card) run.resolvePick(chosen, List.copyOf(candidates)));
                }

                @Override
                public PaymentDecision visit(CostSacrifice sacrifice) {
                    // The AI picks what to sacrifice while paying this cost. Follow the script
                    // when the scenario chose which permanent to sacrifice.
                    if (sacrifice.payCostFromSource() || !Integer.valueOf(1).equals(sacrifice.getAbilityAmount(sa))) {
                        return super.visit(sacrifice);
                    }
                    JsonObject chosen = run.takeFor(player, "sacrifice");
                    CardCollection candidates = CardLists.getValidCards(player.getCardsIn(ZoneType.Battlefield),
                            sacrifice.getType().split(";"), player, sa.getHostCard(), sa);
                    candidates = CardLists.filter(candidates, CardPredicates.canBeSacrificedBy(sa, true));
                    if (chosen == null) {
                        // Vellum asks nothing when one permanent can pay, as for a kicker that
                        // sacrifices a creature (Vicious Offering), and pays with it; Forge's AI
                        // may decline to sacrifice it.
                        return candidates.size() == 1 ? PaymentDecision.card(candidates.get(0))
                                : super.visit(sacrifice);
                    }
                    return PaymentDecision.card((Card) run.resolvePick(chosen, List.copyOf(candidates)));
                }
            });
        }

        /**
         * Forge asks for the new targets of a spell or ability whose targets an effect changes
         * (`ChangeTargetsEffect`), and its AI never changes them. Vellum's answer of purpose
         * "change-target" (a target that must change) or "retarget" names the new target. If
         * a target must change and Vellum chose the only alternative silently, take that one.
         */
        @Override
        public forge.game.spellability.TargetChoices chooseNewTargetsFor(SpellAbility ability, Predicate<GameObject> filter, boolean optional) {
            SpellAbility sa = ability instanceof WrappedAbility wrapped ? wrapped.getWrappedAbility() : ability;
            if (!sa.usesTargeting()) {
                return null;
            }
            forge.game.spellability.TargetChoices old = sa.getTargets();
            List<GameObject> options = new ArrayList<>();
            for (GameObject option : run.candidates(sa)) {
                if (!old.contains(option) && (filter == null || filter.test(option))) {
                    options.add(option);
                }
            }
            JsonObject next = run.peekPastAsserts();
            boolean retargeting = run.isAnswerFor(next, player, "retarget");
            if (retargeting && (old.isEmpty() || options.isEmpty())) {
                // This part has no choice to make. Leave the answer for the next part.
                return old;
            }
            JsonObject pick = run.isAnswerFor(next, player, "change-target") || retargeting
                    ? run.take(player, Set.of("Target"), "new target")
                    : null;
            if (pick != null && retargeting) {
                // "Choose new targets" (CR 115.7d): one answer for each old target, in order,
                // naming that target to keep it or another legal one to change it.
                List<GameObject> keptOrNew = new ArrayList<>();
                List<GameObject> olds = new ArrayList<>();
                for (GameObject o : old) {
                    olds.add(o);
                }
                for (int i = 0; i < olds.size(); i++) {
                    JsonObject each = i == 0 ? pick : run.take(player, Set.of("Target"), "new target");
                    // The old target comes first, so that naming it keeps it even when another
                    // legal object (such as a trigger on the stack) has the same name.
                    List<GameObject> choices = new ArrayList<>();
                    choices.add(olds.get(i));
                    choices.addAll(options);
                    keptOrNew.add(run.resolvePick(each, choices));
                }
                sa.resetTargets();
                for (int i = 0; i < keptOrNew.size(); i++) {
                    GameObject target = keptOrNew.get(i);
                    sa.getTargets().add(target);
                    // A new recipient gets the share assigned to this position on the original.
                    Integer share = old.getDividedValue(olds.get(i));
                    if (share != null) {
                        sa.addDividedAllocation(target, share);
                    }
                }
                return sa.getTargets();
            }
            GameObject chosen;
            if (pick != null) {
                chosen = run.resolvePick(pick, options);
            } else if (!optional && options.size() == 1 && old.size() == 1) {
                chosen = options.get(0);
            } else {
                return super.chooseNewTargetsFor(ability, filter, optional);
            }
            sa.resetTargets();
            sa.getTargets().add(chosen);
            return sa.getTargets();
        }

        /** The party this player chose, less those already given to one of Forge's types. */
        private final List<Card> party = new ArrayList<>();

        @Override
        public <T extends GameEntity> T chooseSingleEntityForEffect(FCollectionView<T> options, DelayedReveal delayedReveal, SpellAbility sa, String title, boolean isOptional, Player targetedPlayer, Map<String, Object> params) {
            stopIfAbandoned();
            // Forge asks which source a shield of an amount applies to first, and prevents all it
            // can of that source's damage. Vellum's "damage-share" asks how much of the shield
            // applies to the first source on the battlefield, so none means another goes first.
            // Forge can't play a share between those two.
            if (title != null && title.startsWith(Localizer.getInstance().getMessage("lblChooseSource"))) {
                JsonObject share = run.takeFor(player, "damage-share");
                if (share != null) {
                    List<GameEntity> sources = new ArrayList<>();
                    for (Card card : getGame().getCardsIn(ZoneType.Battlefield)) {
                        if (options.contains(card)) {
                            sources.add(card);
                        }
                    }
                    @SuppressWarnings("unchecked")
                    T source = (T) sources.get(share.get("n").getAsInt() > 0 ? 0 : 1);
                    return source;
                }
            }
            // Forge asks a mutating spell's controller which card goes on top (`MutateEffect`);
            // Vellum asks over (yes) or under (CR 702.140c).
            if (sa != null && sa.getApi() == ApiType.Mutate) {
                JsonObject pick = run.take(player, YES_NO, "mutate over " + options);
                if (pick != null) {
                    boolean over = pick.get("pick").getAsString().equals("Yes");
                    for (T option : options) {
                        if ((option instanceof Card c && c.getId() == sa.getHostCard().getId()) == over) {
                            return option;
                        }
                    }
                }
            }
            // "Each player chooses a party": Vellum asks for a creature of each type in turn. Forge
            // asks in no fixed order of the types, offers every player's creatures, and offers one
            // again for each of its types. So all of this player's answers are taken at the first
            // question, and each type gets one of those creatures: those with the fewest types to
            // choose from first, so that each finds a place.
            if (sa != null && "Party".equals(sa.getParam("ChooseEach")) && run.mode != Run.Mode.ADVANCE) {
                if (run.isAnswerFor(run.peekPastAsserts(), player, "keep-up-to")) {
                    party.clear();
                    List<Card> mine = new ArrayList<>(player.getCreaturesInPlay());
                    for (JsonObject pick = run.takeFor(player, "keep-up-to"); pick != null;
                            pick = run.takeFor(player, "keep-up-to")) {
                        if (pick.has("card")) {
                            Card member = (Card) run.resolvePick(pick, mine);
                            mine.remove(member);
                            party.add(member);
                        }
                    }
                }
                T member = options.stream().filter(option -> option instanceof Card c && party.contains(c))
                        .min(Comparator.comparingLong(option -> CardType.Constant.PARTY_TYPES.stream()
                                .filter(type -> ((Card) option).getType().hasCreatureType(type)).count()))
                        .orElse(null);
                party.remove(member);
                return member;
            }
            // The creature a card with cipher is encoded on, which Forge asks for even of one.
            if (sa != null && sa.getApi() == ApiType.Encode) {
                JsonObject encoded = run.takeFor(player, "encode-creature");
                if (encoded != null) {
                    @SuppressWarnings("unchecked")
                    T host = (T) run.resolvePick(encoded, List.copyOf(options));
                    return host;
                }
            }
            // The Room of the door to unlock, chosen as the effect resolves: Vellum's answer of
            // purpose "door" names it, and stays for the choice of the door that follows.
            if (sa != null && sa.getApi() == ApiType.UnlockDoor && options.size() > 1) {
                JsonObject door = run.peekFor(player, "door");
                if (door != null) {
                    for (T option : options) {
                        if (option instanceof Card card && Run.named(card, door.get("card").getAsString())) {
                            return option;
                        }
                    }
                    throw new StepFailed("Room " + door + " among " + options);
                }
            }
            // Forge also asks which player separates the cards, with one player to choose from.
            if (options.size() > 1 && options.get(0) instanceof Player) {
                Player chooser = run.takePileChooser(player);
                for (T option : options) {
                    if (option == chooser) {
                        return option;
                    }
                }
            }
            // Vellum's choice of a player (purpose "choose-player", an `Opt::Player`), as "As this
            // creature enters, choose a player." asks.
            JsonObject playerPick = run.takeFollowingFor(player, "choose-player");
            if (playerPick != null) {
                Player chosenPlayer = run.game.getRegisteredPlayers().get(playerPick.get("player").getAsInt());
                for (T option : options) {
                    if (option == chosenPlayer) {
                        return option;
                    }
                }
                throw new StepFailed("player " + chosenPlayer + " among " + options);
            }
            // The legend rule can ask before the script's next target or card choice.
            if (sa != null && sa.getApi() == ApiType.InternalLegendaryRule) {
                JsonObject pick = run.takeFollowingFor(player, "legend-rule");
                if (pick != null) {
                    @SuppressWarnings("unchecked")
                    T chosen = (T) run.resolvePick(pick, List.copyOf(options));
                    lastPicks.add(chosen);
                    return chosen;
                }
                return super.chooseSingleEntityForEffect(options, delayedReveal, sa, title, isOptional, targetedPlayer, params);
            }
            // "You may cast any number of spells from among them" (`PlayEffect`): each offer of
            // Vellum's is one pick of a card, which Forge asks here and then casts in
            // `playSaFromPlayEffect`, or a pass. Vellum asks no more once nothing can be cast.
            // "You may cast a spell with mana value 3 or less from your hand" asks the same way:
            // the offer's answer names both the card and the cast.
            if (sa != null && sa.getApi() == ApiType.Play && isOptional && ("All".equals(sa.getParam("Amount"))
                    || run.isAnswer(run.peekPastAsserts(), player, Set.of("CastOffer")))) {
                JsonObject pick = run.take(player, Set.of("CastOffer"), "cast one of " + options);
                if (pick == null || !pick.has("card")) {
                    return null;
                }
                offered = pick;
                for (T option : options) {
                    if (option instanceof Card card && Run.named(card, pick.get("card").getAsString())) {
                        return option;
                    }
                }
                if (run.paymentDoubt != null && options.isEmpty()) {
                    throw new Unsupported("Forge's AI could not make " + run.paymentDoubt);
                }
                throw new StepFailed("no " + pick + " among " + options);
            }
            // The permanent a copy effect copies is Vellum's one pick of it, whatever the count.
            boolean copying = sa != null && (sa.getApi() == ApiType.Clone || choosesCopied(sa));
            if (options.size() == 1 && !isOptional && !copying) {
                return options.get(0);
            }
            T kept = chooseKeepByType(List.copyOf(options), title);
            if (kept != null) {
                return kept;
            }
            List<T> picked = pickMany(List.copyOf(options), isOptional || copying ? 0 : 1, 1, "choose " + title);
            if (picked == null) {
                // "Choose that player or a permanent they control, copy that spell" (Zevlor): Vellum
                // asks nothing where the copy could target none of them, as then no choice makes a
                // copy (CR 707.10c). Forge asks all the same, and its AI expects only cards.
                if (sa != null && sa.getApi() == ApiType.CopySpellAbility && options.get(0) instanceof Player) {
                    return options.get(0);
                }
                return super.chooseSingleEntityForEffect(options, delayedReveal, sa, title, isOptional, targetedPlayer, params);
            }
            return picked.isEmpty() ? null : picked.get(0);
        }

        @Override
        public <T extends GameEntity> List<T> chooseEntitiesForEffect(FCollectionView<T> options, int min, int max, DelayedReveal delayedReveal, SpellAbility sa, String title, Player relatedPlayer, Map<String, Object> params) {
            if (max == 1) {
                T kept = chooseKeepByType(List.copyOf(options), title);
                if (kept != null) {
                    return List.of(kept);
                }
            }
            List<T> picked = pickMany(List.copyOf(options), min, max, "choose " + title);
            return picked != null ? picked : super.chooseEntitiesForEffect(options, min, max, delayedReveal, sa, title, relatedPlayer, params);
        }

        /**
         * Cards to reveal from the hand, as amplify's "reveal any number of cards from your hand
         * that share a creature type with it" (CR 702.38a): Vellum picks them one after another
         * and ends with Done, or asks no more once none is left.
         */
        @Override
        public CardCollectionView chooseCardsToRevealFromHand(int min, int max, CardCollectionView valid) {
            List<Card> picked = pickMany(List.copyOf(valid), min, max, "reveal");
            return picked != null ? new CardCollection(picked) : super.chooseCardsToRevealFromHand(min, max, valid);
        }

        @Override
        public CardCollectionView chooseCardsForEffect(CardCollectionView options, SpellAbility sa, String title, int min, int max, boolean isOptional, Map<String, Object> params) {
            stopIfAbandoned();
            if (defenderChosen != null) {
                String name = defenderChosen.get("card").getAsString();
                defenderChosen = null;
                return new CardCollection(options.stream().filter(c -> Run.named(c, name)).findFirst()
                        .orElseThrow(() -> new StepFailed("damage to " + name + " among " + options)));
            }
            if (sa != null && sa.getParamOrDefault("Choices", "").contains("ChosenType")) {
                run.orderTypePick(player, options);
            }
            if (!countedGraveyardPicks.isEmpty()) {
                List<Card> picks = countedGraveyardPicks;
                countedGraveyardPicks = List.of();
                if (picks.size() != max || !options.containsAll(picks)) {
                    throw new StepFailed("counted graveyard picks " + picks + " among " + options);
                }
                return new CardCollection(picks);
            }
            if (sa != null && sa.hasParam("LeftRightPile") && sa.getParam("ValidCards").contains("attacking")) {
                return attackersLabelledLeft(options);
            }
            if (distributes(sa)) {
                List<Card> remaining = new ArrayList<>(options);
                CardCollection picked = new CardCollection();
                for (JsonObject share : run.shares) {
                    String name = share.get("card").getAsString();
                    Card card = remaining.stream().filter(c -> Run.named(c, name)).findFirst()
                            .orElseThrow(() -> new StepFailed("counters on " + name + " among " + options));
                    remaining.remove(card);
                    picked.add(card);
                }
                return picked;
            }
            if (isOptional && max == 1 && sa != null && sa.getApi() == ApiType.ChooseCard
                    && "Library".equals(sa.getParam("ChoiceZone"))
                    && "Card.ChosenType+YouOwn+IsImprinted".equals(sa.getParam("Choices"))) {
                CardCollectionView picked = chooseRevealedCardOfType(options, sa);
                if (picked != null) {
                    return picked;
                }
            }
            if (isOptional && max == 2 && isNextPurpose("enter-as-copy")) {
                // "You may exile two creature cards from graveyards. If you do, it enters as a copy
                // of one of those cards": with exactly two Vellum asks only which one to copy. Forge
                // also offers the entering card itself when it comes from a graveyard (CR 614.13a).
                List<Card> pair = new ArrayList<>(options);
                pair.remove(sa.getHostCard());
                if (pair.size() == max) {
                    return new CardCollection(pair);
                }
            }
            if (max == 1) {
                Card kept = chooseKeepByType(List.copyOf(options), title);
                if (kept != null) {
                    return new CardCollection(List.of(kept));
                }
            }
            if (sa != null && sa.getApi() == ApiType.ChooseCard && sa.hasParam("Secretly")) {
                // "You and target opponent each secretly choose a creature": Vellum asks in turn
                // order, and Forge the target first.
                run.answerFirst(player, "choose");
            }
            List<Card> picked = pickMany(List.copyOf(options), isOptional ? 0 : min, max, "choose " + title);
            return picked != null ? new CardCollection(picked) : super.chooseCardsForEffect(options, sa, title, min, max, isOptional, params);
        }

        /**
         * "For each attacking creature you control, choose "left" or "right"": Forge asks once for
         * every attacker of the left label. Vellum asks about one attacker after another, in the
         * order of the battlefield, with 0 for left, and asks nothing where no creature can be in
         * a pile, when either label means the same.
         */
        private CardCollectionView attackersLabelledLeft(CardCollectionView attackers) {
            CardCollection left = new CardCollection();
            for (Card attacker : attackers) {
                JsonObject label = run.takeFor(player, "choose-revealed-pile");
                if (label == null) {
                    break;
                }
                if (label.get("n").getAsInt() == 0) {
                    left.add(attacker);
                }
            }
            return left;
        }

        /** Whether the first of two piles is chosen: Vellum's pile 0, the face-down one. */
        @Override
        public boolean chooseCardsPile(SpellAbility sa, CardCollectionView pile1, CardCollectionView pile2, String faceUp) {
            JsonObject exiled = run.takeFor(player, "exiled-piles");
            if (exiled != null) {
                SpellAbility chosen = sa.getAdditionalAbility("ChosenPile");
                boolean turningUp = chosen != null && chosen.getApi() == ApiType.SetState
                        && "TurnFaceUp".equals(chosen.getParam("Mode"));
                // The first answer names a pile in exile order. The second names the face-down
                // pile as 0, including when the other pile was empty.
                boolean firstIsZero = turningUp || (pile1.isEmpty()
                        ? pile2.stream().noneMatch(Card::isFaceDown)
                        : pile1.stream().allMatch(Card::isFaceDown));
                return (exiled.get("n").getAsInt() == 0) == firstIsZero;
            }
            JsonObject pick = run.take(player, CHOOSE_PILE, "choose a pile");
            // Where the pile not chosen is exiled and the chosen one searched, Vellum asks
            // which to exile.
            SpellAbility unchosen = sa.getAdditionalAbility("UnchosenPile");
            boolean asksExiled = unchosen != null && "Exile".equals(unchosen.getParam("Destination"))
                    && sa.hasParam("FaceDown");
            return pick != null
                    ? (pick.get("n").getAsInt() == 0) != asksExiled
                    : super.chooseCardsPile(sa, pile1, pile2, faceUp);
        }

        /** Replays one category's choice from the battlefield on resolution. */
        private <T extends GameEntity> T chooseKeepByType(List<T> options, String title) {
            if (options.size() < 2
                    || !run.isAnswer(run.peekPastAsserts(), player, KEEP_BY_TYPE)
                    || !options.stream().allMatch(o -> o instanceof Card c && c.isInZone(ZoneType.Battlefield))) {
                return null;
            }
            JsonObject step = run.peekPastAsserts();
            Set<String> category = new HashSet<>();
            if (step.has("category")) {
                for (JsonElement type : step.getAsJsonArray("category")) {
                    category.add(type.getAsString());
                }
            }
            if (!category.isEmpty() && !options.stream().allMatch(o ->
                    ((Card) o).getType().getCoreTypes().stream().anyMatch(t -> category.contains(t.name().toUpperCase(Locale.ROOT))))) {
                return null;
            }
            JsonObject pick = run.take(player, KEEP_BY_TYPE, "keep " + title);
            if (pick == null) {
                return null;
            }
            @SuppressWarnings("unchecked")
            T kept = (T) run.resolvePick(pick, options);
            lastPicks.add(kept);
            return kept;
        }

        /**
         * "You may put a creature card and/or a land card from among them onto the battlefield": Forge
         * asks once for a card of each kind, in no fixed order. Vellum asks for each kind the card
         * names, in turn, whether to take one and then which, and asks which only of cards that
         * differ. A kind with no card left is not asked about.
         */
        @Override
        public CardCollection chooseCardsForEffectMultiple(Map<String, CardCollection> validMap, SpellAbility sa, String title, boolean isOptional) {
            if (run.mode == Run.Mode.ADVANCE || !isOptional || !run.isAnswer(run.peekPastAsserts(), player, YES_NO)) {
                return super.chooseCardsForEffectMultiple(validMap, sa, title, isOptional);
            }
            CardCollection chosen = new CardCollection();
            for (String kind : sa.getParamOrDefault("ChangeValid", "").split(",")) {
                CardCollection left = new CardCollection(validMap.getOrDefault(kind, new CardCollection()));
                left.removeAll(chosen);
                if (left.isEmpty() || !yes(YES_NO, "take a " + kind + " card", false)) {
                    continue;
                }
                Card card = left.getFirst();
                if (left.stream().map(Card::getName).distinct().count() > 1) {
                    JsonObject pick = run.take(player, OBJECTS, "which " + kind + " card to take");
                    if (pick != null) {
                        card = (Card) run.resolvePick(pick, left);
                    }
                }
                chosen.add(card);
                lastPicks.add(card);
            }
            return chosen;
        }

        /**
         * Forge offers one type at a time from the revealed cards, which the host holds as
         * imprinted cards during these callbacks. Vellum offers one set, so assign each
         * scripted card a distinct type before answering Forge's first prompt.
         */
        private CardCollectionView chooseRevealedCardOfType(CardCollectionView options, SpellAbility sa) {
            if (run.typeSelection == null || run.typeSelection.ability() != sa) {
                run.finishTypeSelection();
                JsonObject head = run.peekPastAsserts();
                if (run.mode == Run.Mode.ADVANCE || !run.isAnswer(head, player, TAKE_BY_TYPE)) {
                    return null;
                }
                int limit = head.has("limit") ? head.get("limit").getAsInt() : Integer.MAX_VALUE;
                List<Card> revealed = new ArrayList<>(sa.getHostCard().getImprintedCards());
                Map<String, Card> byType = new LinkedHashMap<>();
                while (byType.size() < limit && run.isAnswer(run.peekPastAsserts(), player, TAKE_BY_TYPE)) {
                    JsonObject pick = run.take(player, TAKE_BY_TYPE, "choose cards of distinct types");
                    if (pick.get("pick").getAsString().equals("Done")) {
                        break;
                    }
                    Card card = (Card) run.resolvePick(pick, revealed);
                    revealed.remove(card);
                    if (!assignType(card, byType, new HashSet<>())) {
                        throw new StepFailed("no distinct type for " + card + " with " + byType);
                    }
                }
                run.typeSelection = new Run.TypeSelection(sa, byType);
            }
            String type = sa.getHostCard().getChosenType();
            if (type == null || type.isEmpty()) {
                throw new StepFailed("Forge offered a revealed-card choice without a card type");
            }
            Card card = run.typeSelection.byType().remove(type.toLowerCase(Locale.ROOT));
            CardCollection picked = new CardCollection();
            if (card != null) {
                if (!options.contains(card)) {
                    throw new StepFailed("Forge did not offer " + card + " as " + type + " among " + options);
                }
                picked.add(card);
                lastPicks.add(card);
            }
            return picked;
        }

        /** Try another type for an earlier card if this card needs its current type. */
        private static boolean assignType(Card card, Map<String, Card> byType, Set<String> tried) {
            for (var type : card.getType().getCoreTypes()) {
                String name = type.name().toLowerCase(Locale.ROOT);
                if (tried.add(name)) {
                    Card previous = byType.get(name);
                    if (previous == null || assignType(previous, byType, tried)) {
                        byType.put(name, card);
                        return true;
                    }
                }
            }
            return false;
        }

        @Override
        public CardCollectionView choosePermanentsToSacrifice(SpellAbility sa, int min, int max, CardCollectionView valid, String message) {
            if (min == 1 && max == 1 && valid.size() == 1) {
                run.takeForcedSacrifice(player, valid.get(0));
            }
            if ((sa.isEmerge() || sa.isOffering()) && run.sacrificePayment != null && !run.sacrificePayment.isEmpty()) {
                // Emerge's or offering's sacrifice is chosen as the cost is adjusted, which the script
                // recorded among the cast's cost picks.
                Card chosen = (Card) run.resolvePick(run.sacrificePayment.poll(), List.copyOf(valid));
                return new CardCollection(chosen);
            }
            if (sa.getApi() == ApiType.Balance) {
                CardCollection given = allButKept(valid, min);
                if (given != null) {
                    return given;
                }
            }
            List<Card> picked = pickMany(List.copyOf(valid), min, max, "sacrifice");
            return picked != null ? new CardCollection(picked) : super.choosePermanentsToSacrifice(sa, min, max, valid, message);
        }

        /**
         * The permanents or cards of `valid` that Balance's effect has the player sacrifice or discard.
         * Forge asks which `given` to give up, and Vellum asks which to keep, one at a time (its
         * purpose "keep-exactly"). Null where the script has no such answer.
         */
        private CardCollection allButKept(CardCollectionView valid, int given) {
            JsonObject pick = run.takeFor(player, "keep-exactly");
            if (pick == null) {
                return null;
            }
            CardCollection left = new CardCollection(valid);
            int keep = valid.size() - given;
            while (pick != null) {
                left.remove((Card) run.resolvePick(pick, List.copyOf(left)));
                keep--;
                pick = keep > 0 ? run.takeFollowingFor(player, "keep-exactly") : null;
            }
            if (keep > 0 && !alike(List.copyOf(left))) {
                throw new StepFailed("missing " + keep + " picks to keep among " + left);
            }
            return new CardCollection(left.subList(keep, left.size()));
        }

        @Override
        public CardCollectionView chooseCardsToDiscardToMaximumHandSize(int count) {
            // CR 514.1: the active player discards down to their maximum hand size.
            // Forge asks for the batch, while Vellum records one answer per card.
            Set<String> kinds = Set.of("ChooseObject");
            JsonObject head = run.peekPastAsserts();
            if (!run.isAnswerFor(head, player, "cleanup") || !run.isAnswer(head, player, kinds)) {
                return super.chooseCardsToDiscardToMaximumHandSize(count);
            }
            List<Card> remaining = new ArrayList<>(player.getCardsIn(ZoneType.Hand));
            CardCollection picked = new CardCollection();
            JsonObject pick = run.take(player, kinds, "cleanup discard");
            if (pick == null) {
                return super.chooseCardsToDiscardToMaximumHandSize(count);
            }
            while (pick != null) {
                Card card = (Card) run.resolvePick(pick, remaining);
                remaining.remove(card);
                picked.add(card);
                if (picked.size() == count) {
                    return picked;
                }
                pick = run.takeFollowingFor(player, kinds, "cleanup");
            }
            int missing = count - picked.size();
            if (remaining.size() != missing && !alike(remaining)) {
                throw new StepFailed("missing " + missing + " cleanup discard picks among " + remaining);
            }
            picked.addAll(remaining.subList(0, missing));
            return picked;
        }

        @Override
        public CardCollection chooseCardsToDiscardFrom(Player p, SpellAbility sa, CardCollection valid, int min, int max, CardCollectionView visible) {
            if (sa != null && sa.getApi() == ApiType.Balance) {
                CardCollection given = allButKept(valid, min);
                if (given != null) {
                    return given;
                }
            }
            List<Card> picked = pickMany(List.copyOf(valid), min, max, "discard");
            return picked != null ? new CardCollection(picked) : super.chooseCardsToDiscardFrom(p, sa, valid, min, max, visible);
        }

        @Override
        public CardCollectionView chooseCardsForCost(CardCollectionView options, SpellAbility sa, CostPartWithList cpl, int amount, boolean isOptional, String prompt) {
            if (!enlistPicks.isEmpty() && cpl instanceof forge.game.cost.CostEnlist) {
                Card chosen = (Card) run.resolvePick(enlistPicks.poll(), List.copyOf(options));
                return new CardCollection(chosen);
            }
            if (sa != null && sa.isHarmonize() && harmonizeTap != null && options.contains(harmonizeTap)) {
                return new CardCollection(harmonizeTap);
            }
            List<Card> picked = pickMany(List.copyOf(options), isOptional ? 0 : amount, amount, "cost " + prompt);
            return picked != null ? new CardCollection(picked) : super.chooseCardsForCost(options, sa, cpl, amount, isOptional, prompt);
        }

        /**
         * The cards delve exiles for the spell's generic mana (CR 702.66a), which Forge asks before
         * any mana is paid. The script's picks answer it; with none, Forge's AI chooses.
         */
        @Override
        public CardCollectionView chooseCardsToDelve(int genericAmount, CardCollection grave) {
            if (run.exilePayment != null && run.exilePayment.delve() != null) {
                JsonArray delve = run.exilePayment.delve();
                if (delve.size() > genericAmount) {
                    throw new StepFailed("too many scripted delve cards for " + genericAmount + " generic mana");
                }
                CardCollection remaining = new CardCollection(grave);
                CardCollection picked = new CardCollection();
                for (JsonElement pick : delve) {
                    Card card = (Card) run.resolvePick(pick.getAsJsonObject(), List.copyOf(remaining));
                    remaining.remove(card);
                    picked.add(card);
                }
                return picked;
            }
            scriptRanOut = false;
            List<Card> picked = pickMany(List.copyOf(grave), 0, genericAmount, "delve");
            if (picked == null) {
                return super.chooseCardsToDelve(genericAmount, grave);
            }
            // When the script's picks end without a Done and the cards left are all one name,
            // Vellum exiled as many of them as the generic mana still needed without asking
            // (CR 702.66a: each exiled card pays for {1}), so the harness does the same.
            // Forge would otherwise pay for the missing mana with nothing and not cast.
            List<Card> remaining = new ArrayList<>(grave);
            remaining.removeAll(picked);
            if (scriptRanOut && !picked.isEmpty() && alike(remaining)) {
                picked.addAll(remaining.subList(0, Math.min(genericAmount - picked.size(), remaining.size())));
            }
            return new CardCollection(picked);
        }

        /** Whether the next answer of the script, this player's, is to a prompt for `purpose`. */
        private boolean isNextPurpose(String purpose) {
            JsonObject step = run.peekPastAsserts();
            return step != null && step.has("purpose") && run.isAnswerFor(step, player, purpose);
        }

        /** Card picks until Done or `max`, or null if the script has none here. */
        <T> List<T> pickMany(List<T> options, int min, int max, String question) {
            return pickMany(options, min, max, question, min == 0 ? OPTIONAL_OBJECTS : OBJECTS, OBJECTS);
        }

        private <T> List<T> pickMany(List<T> options, int min, int max, String question,
                                    Set<String> firstKinds, Set<String> followingKinds) {
            if (options.size() == min && min == max) {
                List<T> settled = question.equals("discard") ? settledDiscards(options) : new ArrayList<>(options);
                lastPicks.addAll(settled);
                return settled;
            }
            JsonObject firstStep = run.peekPastAsserts();
            String purpose = firstStep != null && firstStep.has("purpose") && !firstStep.get("purpose").isJsonNull()
                    ? firstStep.get("purpose").getAsString()
                    : null;
            if (options.isEmpty()) {
                // Nothing to pick: the next answer is for a later question.
                return new ArrayList<>();
            }
            if ("search-pair".equals(purpose) && max == 1 && run.isAnswerFor(firstStep, player, purpose)
                    && !run.orderSearchPair(player, options) && min == 0) {
                return new ArrayList<>();
            }
            JsonObject pick = run.take(player, firstKinds, question + " from " + options);
            if (pick == null) {
                return null;
            }
            lastPurpose = purpose;
            List<T> remaining = new ArrayList<>(options);
            List<T> picked = new ArrayList<>();
            // Vellum asks whether to take an optional pick, then which, unless only one can be taken.
            if (pick.get("pick").getAsString().equals("No")) {
                return picked;
            }
            if (pick.get("pick").getAsString().equals("Yes")) {
                if (options.size() == 1) {
                    picked.add(options.get(0));
                    return picked;
                }
                pick = run.takeFollowing(player, followingKinds);
                if (pick == null && alike(options)) {
                    // Vellum does not ask which of several identical cards to take.
                    picked.add(options.get(0));
                    lastPicks.add(options.get(0));
                    return picked;
                }
                if (pick == null) {
                    throw new StepFailed("a Yes to " + question + " without a pick among " + options);
                }
            }
            while (pick != null && !pick.get("pick").getAsString().equals("Done")) {
                @SuppressWarnings("unchecked")
                T chosen = (T) run.resolvePick(pick, (List<? extends GameObject>) remaining);
                remaining.remove(chosen);
                picked.add(chosen);
                lastPicks.add(chosen);
                if (picked.size() >= max || remaining.isEmpty()) {
                    // Vellum asks again only while there is a card left to pick, so an answer
                    // after the last card belongs to its next question.
                    break;
                }
                pick = run.takeFollowingFor(player, followingKinds, purpose);
                if (pick == null && purpose != null && picked.size() < min) {
                    // The scenario may check the game between two picks of one choice, as
                    // that no card is discarded until every opponent has chosen (CR 101.4).
                    pick = run.takeFor(player, purpose);
                }
            }
            if (picked.isEmpty() && max > 1 && "look".equals(purpose)) {
                // Vellum asks "up to two" of a hand as one pick after another, and asks again
                // after a Done; Forge asks once, so the Dones that follow answer nothing.
                while (run.takeFollowingFor(player, Set.of("ChooseUpTo"), purpose) != null) {
                    // consumed
                }
            }
            // The picks short of `min` that Vellum made unasked, its choice settled: as many
            // options left as picks, or all of them alike, as the second of Thirst for
            // Discovery's two discards from a hand of identical basic lands.
            scriptRanOut = pick == null;
            int missing = min - picked.size();
            if (pick == null && missing > 0 && (remaining.size() == missing || alike(remaining))) {
                List<T> settled = remaining.subList(0, Math.min(missing, remaining.size()));
                picked.addAll(settled);
                lastPicks.addAll(settled);
            }
            return picked;
        }

        /**
         * A discard of every card there, which Forge does not ask about. Vellum asks which goes
         * next while two or more are left: those answers are taken here, and give the order.
         */
        private <T> List<T> settledDiscards(List<T> options) {
            List<T> remaining = new ArrayList<>(options);
            List<T> picked = new ArrayList<>();
            JsonObject pick = remaining.size() > 1 ? run.takeFor(player, "discard") : null;
            while (pick != null) {
                @SuppressWarnings("unchecked")
                T chosen = (T) run.resolvePick(pick, (List<? extends GameObject>) remaining);
                remaining.remove(chosen);
                picked.add(chosen);
                pick = remaining.size() > 1 ? run.takeFollowingFor(player, "discard") : null;
            }
            picked.addAll(remaining);
            return picked;
        }

        /** Whether `options` are all cards of one name, which Vellum does not tell apart. */
        static boolean alike(List<?> options) {
            String name = null;
            for (Object option : options) {
                if (!(option instanceof Card card)) {
                    return false;
                }
                if (name != null && !card.getName().equals(name)) {
                    return false;
                }
                name = card.getName();
            }
            return name != null;
        }

        @Override
        public CardCollectionView orderMoveToZoneList(CardCollectionView cards, ZoneType destination, SpellAbility source) {
            // A search can ask which cards to find and then how to order those same cards.
            boolean scriptedLibraryOrder = destination == ZoneType.Library
                    && run.isAnswerFor(run.peekPastAsserts(), player, "arrange");
            if (!scriptedLibraryOrder && !cards.isEmpty() && lastPicks.containsAll(cards)) {
                return cards;
            }
            // "Choose creatures you control one at a time": Vellum picks each in turn and takes
            // the last unasked, and Forge takes the whole order, first first.
            if (destination == ZoneType.None && source != null && source.getApi() == ApiType.RepeatEach) {
                List<Card> rest = new ArrayList<>(cards);
                CardCollection ordered = new CardCollection();
                while (rest.size() > 1) {
                    JsonObject pick = run.takeFollowingAmong(player, Set.of("ChooseObject"), rest);
                    if (pick == null) {
                        break;
                    }
                    Card card = (Card) run.resolvePick(pick, rest);
                    ordered.add(card);
                    rest.remove(card);
                }
                ordered.addAll(rest);
                return ordered;
            }
            // "Put them back in any order": Vellum picks from the top down, and Forge moves each
            // onto the last, so its list runs from the bottom up.
            boolean topOfLibrary = source != null && (
                    source.getApi() == ApiType.RearrangeTopOfLibrary
                    // What a fateseal of several cards leaves on top.
                    || (destination == ZoneType.Library && source.getApi() == ApiType.Dig
                        && "Any".equals(source.getParam("ChangeNum"))
                        && "0".equals(source.getParam("LibraryPosition2")))
                    // The cards of a look not put into the graveyard, as Cruel Fate's.
                    || (destination == ZoneType.Library && source.getApi() == ApiType.Dig
                        && "Graveyard".equals(source.getParam("DestinationZone"))
                        && "0".equals(source.getParam("LibraryPosition2")))
                    || (destination == ZoneType.Library && source.getApi() == ApiType.ChangeZone
                        && "0".equals(source.getParamOrDefault("LibraryPosition", "0"))));
            if (topOfLibrary && cards.size() > 1) {
                List<Card> rest = new ArrayList<>(cards);
                List<Card> topDown = new ArrayList<>();
                while (rest.size() > 1) {
                    JsonObject pick = run.takeFollowingAmong(player, Set.of("ChooseObject"), rest);
                    if (pick == null) {
                        break;
                    }
                    Card card = (Card) run.resolvePick(pick, rest);
                    rest.remove(card);
                    topDown.add(card);
                }
                if (!topDown.isEmpty()) {
                    topDown.addAll(rest);
                    Collections.reverse(topDown);
                    return new CardCollection(topDown);
                }
            }
            // A merged permanent's cards, which its owner arranges in a graveyard or library
            // (CR 731.3a): Vellum asks for the lowest of those left, one at a time, the last
            // unasked, as Forge moves them in turn, each onto the last.
            List<Card> components = new ArrayList<>(cards);
            CardCollection arranged = new CardCollection();
            while (components.size() > 1) {
                JsonObject pick = run.takeFollowingFor(player, "pile-order");
                if (pick == null) {
                    break;
                }
                Card card = (Card) run.resolvePick(pick, components);
                components.remove(card);
                arranged.add(card);
            }
            if (!arranged.isEmpty()) {
                arranged.addAll(components);
                return arranged;
            }
            // Cards for the bottom of a library that the script orders next, as Stock Up's rest:
            // Vellum puts each under the one before, the last unasked, as Forge moves them in turn.
            if (destination == ZoneType.Library && cards.size() > 1) {
                List<Card> rest = new ArrayList<>(cards);
                CardCollection order = new CardCollection();
                while (rest.size() > 1) {
                    JsonObject pick = run.takeFollowingAmong(player, Set.of("ChooseObject"), rest);
                    if (pick == null) {
                        break;
                    }
                    Card card = (Card) run.resolvePick(pick, rest);
                    rest.remove(card);
                    order.add(card);
                }
                if (!order.isEmpty()) {
                    order.addAll(rest);
                    return order;
                }
            }
            return super.orderMoveToZoneList(cards, destination, source);
        }

        @Override
        public CardCollectionView chooseCardsToDiscardUnlessType(int num, CardCollectionView hand, String[] uTypes, SpellAbility sa) {
            // Vellum asks whether to discard a card of the type instead when that differs from
            // discarding `num` (a hand of more than one card), then which; else the `num` discards.
            List<Card> ofType = new ArrayList<>();
            for (Card card : hand) {
                if (card.isValid(uTypes, sa.getActivatingPlayer(), sa.getHostCard(), sa)) {
                    ofType.add(card);
                }
            }
            boolean instead = !ofType.isEmpty()
                    && (hand.size() < 2 || yes(YES_NO, "discard " + String.join(",", uTypes) + " instead", false));
            List<Card> options = instead ? ofType : List.copyOf(hand);
            int count = instead ? 1 : Math.min(num, hand.size());
            // With identical cards Vellum asks only whether to discard one instead. Giving
            // the whole decision back to the AI can reverse the answer the player gave.
            if (alike(options) && !run.isAnswerFor(run.peekPastAsserts(), player, "discard")) {
                return new CardCollection(options.subList(0, count));
            }
            List<Card> picked = pickMany(options, count, count, "discard");
            return picked != null ? new CardCollection(picked) : super.chooseCardsToDiscardUnlessType(num, hand, uTypes, sa);
        }

        @Override
        public ImmutablePair<CardCollection, CardCollection> arrangeForScry(CardCollection topN) {
            List<Card> bottom = pickMany(List.copyOf(topN), 0, topN.size(), "scry (to the bottom)");
            if (bottom == null) {
                return super.arrangeForScry(topN);
            }
            return arrangeLibraryTop(topN, bottom, Set.of("ChooseObject"));
        }

        @Override
        public ImmutablePair<CardCollection, CardCollection> arrangeForSurveil(CardCollection topN) {
            Set<String> graveyardPicks = Set.of("SurveilGraveyard");
            List<Card> graveyard = pickMany(List.copyOf(topN), 0, topN.size(),
                    "surveil (to the graveyard)", graveyardPicks, graveyardPicks);
            if (graveyard == null) {
                return super.arrangeForSurveil(topN);
            }
            return arrangeLibraryTop(topN, graveyard, Set.of("SurveilTop"));
        }

        /** The picks for the cards left on top, topmost first, as both Vellum and Forge order them. */
        private ImmutablePair<CardCollection, CardCollection> arrangeLibraryTop(
                CardCollection topN, List<Card> removed, Set<String> kinds) {
            List<Card> rest = new ArrayList<>(topN);
            rest.removeAll(removed);
            CardCollection top = new CardCollection();
            while (rest.size() > 1) {
                JsonObject pick = run.takeFollowing(player, kinds);
                if (pick == null) {
                    break;
                }
                Card card = (Card) run.resolvePick(pick, rest);
                rest.remove(card);
                top.add(card);
            }
            top.addAll(rest);
            return ImmutablePair.of(top, new CardCollection(removed));
        }

        /**
         * Declares the attack of `attacker`, who may be another player than the one who chooses
         * their creatures. The script holds that choice as the attacking player's answer.
         */
        @Override
        public void declareAttackers(Player attacker, Combat combat) {
            JsonObject pick = run.take(attacker, Set.of("Attacker"), "declare attackers");
            if (pick == null) {
                // No attack unless the script says so, or a requirement forces it: Vellum makes the
                // only legal declaration without asking, so the script has no answer for it
                // during an advance.
                attackAsRequired(combat);
                return;
            }
            while (pick != null && pick.get("pick").getAsString().equals("Card")) {
                String name = pick.get("card").getAsString();
                // With one opponent that player is attacked unless the script says otherwise;
                // with more, each attacker's target is one of the script's answers.
                List<Player> opponents = new ArrayList<>(attacker.getOpponents());
                GameEntity defender = opponents.size() == 1 ? opponents.get(0) : null;
                JsonObject target = run.takeFollowing(attacker, Set.of("AttackTarget"));
                if (target != null) {
                    switch (target.get("pick").getAsString()) {
                        case "Player" -> defender = run.game.getRegisteredPlayers().get(target.get("player").getAsInt());
                        case "Card" -> {
                            String targetName = target.get("card").getAsString();
                            // The attacked planeswalker or battle is one an opponent controls, or a
                            // Siege the attacker controls and an opponent protects (CR 310.8b).
                            for (Player opponent : opponents) {
                                if (!run.controlled(opponent, targetName).isEmpty()) {
                                    defender = run.first(opponent, targetName, null);
                                    break;
                                }
                            }
                            if (defender == null || defender instanceof Player) {
                                for (Card own : run.controlled(attacker, targetName)) {
                                    if (own.isBattle()) {
                                        defender = own;
                                        break;
                                    }
                                }
                            }
                        }
                        default -> { }
                    }
                }
                if (defender == null) {
                    throw new StepFailed("no attack target for " + name + " among " + opponents.size() + " opponents");
                }
                GameEntity attacked = defender;
                Card card = run.controlled(attacker, name).stream()
                        .filter(candidate -> !combat.isAttacking(candidate) && CombatUtil.canAttack(candidate, attacked))
                        .findFirst()
                        .orElseThrow(() -> new StepFailed("Forge does not offer " + name + " to attack " + attacked));
                combat.addAttacker(card, attacked);
                pick = run.takeFollowing(attacker, Set.of("Attacker"));
            }
        }

        /**
         * Attacks with the creatures that must attack, where declaring none is illegal. Forge would
         * otherwise ask again without end.
         */
        private void attackAsRequired(Combat combat) {
            if (!CombatUtil.validateAttackers(combat)) {
                combat.getAttackConstraints().getLegalAttackers().getLeft()
                        .forEach(combat::addAttacker);
            }
        }

        /**
         * Asks a player to pay for a blocker. Where another player chose the blocks, Vellum asks
         * once whether their creatures' controller pays for all of them, and No refuses each cost
         * Forge asks for this turn. Otherwise the choice of blockers already said they are paid for.
         */
        @Override
        public boolean payCombatCost(Card card, Cost cost, SpellAbility sa, String prompt) {
            JsonObject pick = run.takeFor(player, "may-pay");
            if (pick != null && pick.get("pick").getAsString().equals("No")) {
                refusedCombatCosts = getGame().getPhaseHandler().getTurn();
            }
            return refusedCombatCosts != getGame().getPhaseHandler().getTurn()
                    && super.payCombatCost(card, cost, sa, prompt);
        }

        /** Declares the blocks of `defender`, who may be another player than the one who chooses them. */
        @Override
        public void declareBlockers(Player defender, Combat combat) {
            JsonObject pick = run.take(player, Set.of("Blocker"), "declare blockers");
            if (pick == null) {
                // No block unless the script says so, or a requirement forces it: Vellum
                // declares the only legal block without asking (provoke's target), so the
                // script has no answer for it during an advance.
                blockAsRequired(defender, combat);
                return;
            }
            while (pick != null && pick.get("pick").getAsString().equals("Card")) {
                // Of several permanents with the name, the first that can block an attacker:
                // Vellum offers only those, and a tapped one cannot.
                String name = pick.get("card").getAsString();
                Card blocker = null;
                List<Card> attackers = new ArrayList<>();
                for (Card candidate : run.controlled(defender, name)) {
                    // A blocker that can block any number of creatures (Palace Guard) is offered
                    // again for the attackers it is not yet blocking; canBlock refuses a blocker
                    // already at its limit.
                    for (Card attacker : combat.getAttackers()) {
                        if (!combat.getBlockers(attacker).contains(candidate)
                                && CombatUtil.canBlock(attacker, candidate, combat)) {
                            attackers.add(attacker);
                        }
                    }
                    if (!attackers.isEmpty()) {
                        blocker = candidate;
                        break;
                    }
                }
                if (blocker == null) {
                    throw new StepFailed("Forge does not let " + run.first(defender, name, null) + " block");
                }
                // Vellum can name the attacker in a separate answer after choosing a blocker.
                JsonObject target = run.takeFollowing(player, Set.of("BlockTarget"));
                Card attacker = target == null ? attackers.get(0) : (Card) run.resolvePick(target, attackers);
                combat.addBlocker(attacker, blocker);
                pick = run.takeFollowing(player, Set.of("Blocker"));
            }
        }

        /**
         * Blocks with each creature that must block an attacker it can block, then with each that
         * must block whatever it can ("target creature blocks this turn if able").
         */
        private void blockAsRequired(Player defender, Combat combat) {
            for (Card blocker : defender.getCreaturesInPlay()) {
                for (Card attacker : blocker.getMustBlockCards()) {
                    if (combat.isAttacking(attacker) && !combat.isBlocking(blocker)
                            && CombatUtil.canBlock(attacker, blocker, combat)) {
                        combat.addBlocker(attacker, blocker);
                    }
                }
                if (combat.isBlocking(blocker)
                        || !StaticAbilityMustBlock.blocksEachCombatIfAble(blocker)) {
                    continue;
                }
                for (Card attacker : combat.getAttackers()) {
                    if (CombatUtil.canBlock(attacker, blocker, combat)) {
                        combat.addBlocker(attacker, blocker);
                        break;
                    }
                }
            }
            // "All creatures able to block it do so."
            for (Card attacker : combat.getAttackers()) {
                if (!attacker.hasStartOfKeyword("All creatures able to block CARDNAME do so.")) {
                    continue;
                }
                for (Card blocker : defender.getCreaturesInPlay()) {
                    if (!combat.isBlocking(blocker) && CombatUtil.canBlock(attacker, blocker, combat)) {
                        combat.addBlocker(attacker, blocker);
                    }
                }
            }
            for (Card attacker : combat.getAttackers()) {
                if (!attacker.hasKeyword("CARDNAME must be blocked if able.")
                        || !combat.getBlockers(attacker).isEmpty()) {
                    continue;
                }
                int minBlockers = Math.max(1, CombatUtil.getMinNumBlockersForAttacker(attacker, defender));
                List<Card> available = new ArrayList<>();
                for (Card blocker : defender.getCreaturesInPlay()) {
                    if (!combat.isBlocking(blocker)
                            && CombatUtil.canBlock(attacker, blocker, combat)) {
                        available.add(blocker);
                    }
                }
                if (available.size() >= minBlockers) {
                    for (int i = 0; i < minBlockers; i++) {
                        combat.addBlocker(attacker, available.get(i));
                    }
                }
            }
        }

        private Map<Card, Integer> divideOnResolution(CardCollectionView recipients, int damage) {
            List<Card> ordered = new ArrayList<>(recipients);
            ordered.sort(java.util.Comparator.comparingLong(Card::getGameTimestamp)
                    .thenComparingInt(c -> c.getController().getCardsIn(ZoneType.Battlefield).indexOf(c)));
            Map<Card, Integer> assigned = new LinkedHashMap<>();
            for (int i = 0; i < ordered.size() && damage > 0; i++) {
                int share = damage;
                if (i < ordered.size() - 1) {
                    JsonObject pick = run.take(player, Set.of("DivideDamage"), "divide damage");
                    if (pick == null) {
                        throw new StepFailed("unscripted divided damage share for " + ordered.get(i));
                    }
                    share = pick.get("n").getAsInt();
                }
                if (share > 0) {
                    assigned.put(ordered.get(i), share);
                    damage -= share;
                }
            }
            return assigned;
        }

        @Override
        public Map<Card, Integer> assignCombatDamage(Card attacker, CardCollectionView blockers,
                CardCollectionView remaining, int damage, GameEntity defender, boolean overrideOrder) {
            // Forge also asks this for damage divided as an ability resolves
            // (DividerOnResolution$), which Vellum asks as a share for each creature but the last.
            if (run.isAnswer(run.peekPastAsserts(), player, Set.of("DivideDamage"))) {
                return divideOnResolution(blockers, damage);
            }
            if (blockers.size() < 2 || getGame().getCombat() == null
                    || !run.isAnswer(run.peekPastAsserts(), player, DAMAGE_DIVISION)) {
                return super.assignCombatDamage(attacker, blockers, remaining, damage, defender, overrideOrder);
            }
            // Vellum names the creatures that receive lethal damage, then ends the
            // division with Done. Spend any excess as Vellum does, in battlefield order.
            // The division can come while the script advances to a later step: Vellum's trace
            // puts the answer after the Advance, because the question arises as combat damage
            // is dealt on the way. Take it then too, and go on advancing afterwards. Left to
            // Forge's AI, the answer stayed at the head of the script, nothing ever asked for
            // it, and the game ran on turn after turn past the step the Advance names.
            Run.Mode advancing = run.mode == Run.Mode.ADVANCE ? run.mode : null;
            if (advancing != null) {
                run.playUnlessAdvancing();
            }
            JsonObject pick = run.take(player, DAMAGE_DIVISION, "divide combat damage");
            if (advancing != null) {
                run.mode = advancing;
            }
            List<Card> candidates = new ArrayList<>(blockers);
            Map<Card, Integer> assigned = new LinkedHashMap<>();
            while (pick != null && pick.get("pick").getAsString().equals("Card")) {
                Card blocker = (Card) run.resolvePick(pick, candidates);
                // Any damage from a source with deathtouch is lethal (CR 702.2c).
                int lethal = attacker.hasKeyword(Keyword.DEATHTOUCH)
                        ? 1
                        : Math.max(1, blocker.getNetToughness() - blocker.getDamage());
                if (lethal > damage) {
                    throw new StepFailed("cannot assign lethal combat damage to " + blocker);
                }
                candidates.remove(blocker);
                assigned.put(blocker, lethal);
                damage -= lethal;
                pick = run.takeFollowing(player, DAMAGE_DIVISION);
            }
            if (damage > 0 && candidates.isEmpty() && defender != null && attacker.hasKeyword(Keyword.TRAMPLE)) {
                assigned.put(null, damage); // Forge's damage entry for the attacked player or planeswalker.
            } else if (damage > 0 && !assigned.isEmpty()) {
                Card first = assigned.keySet().stream()
                        .min(java.util.Comparator.comparingLong(Card::getGameTimestamp)).orElseThrow();
                assigned.merge(first, damage, Integer::sum);
            } else if (damage > 0) {
                // Permanents a scenario's state puts onto the battlefield share a timestamp, and
                // Vellum orders them as the state lists them, which is their battlefield order.
                candidates.sort(java.util.Comparator.comparingLong(Card::getGameTimestamp)
                        .thenComparingInt(c -> c.getController().getCardsIn(ZoneType.Battlefield).indexOf(c)));
                for (Card blocker : candidates) {
                    int belowLethal = Math.max(0, blocker.getNetToughness() - blocker.getDamage() - 1);
                    int assignedHere = Math.min(belowLethal, damage);
                    if (assignedHere > 0) {
                        assigned.put(blocker, assignedHere);
                        damage -= assignedHere;
                    }
                }
                if (damage > 0) {
                    throw new StepFailed("no legal assignment of remaining damage from " + attacker);
                }
            }
            return assigned;
        }

        /**
         * "You may put two cards your opponents own from exile into their owners' graveyards. If you
         * do, ..." is a cost of the trigger in Forge, whose AI takes the cards with the greatest
         * power. Replays the cards Vellum's player picked, or leaves the cost where Vellum asked
         * nothing because there were no more cards than it takes. "Put a card exiled with it into
         * its owner's graveyard. If you do, ..." (Foreboding Steamboat) is such a cost too, and
         * Vellum asks for that one card as a plain choice.
         */
        private void scriptProcess(SpellAbility ability) {
            if (ability.getPayCosts() == null) {
                return;
            }
            boolean processes = run.isAnswerFor(run.peekPastAsserts(), player, "process");
            boolean chooses = ability.getPayCosts().hasSpecificCostType(CostExiledMoveToGrave.class)
                    && run.isAnswerFor(run.peekPastAsserts(), player, "choose");
            if (!processes && !chooses) {
                return;
            }
            ArrayDeque<JsonObject> picks = new ArrayDeque<>();
            if (chooses) {
                picks.add(run.takeFor(player, "choose"));
            } else {
                for (JsonObject pick = run.takeFor(player, "process"); pick != null;
                        pick = run.takeFollowingFor(player, "process")) {
                    picks.add(pick);
                }
            }
            Cost payment = ability.getPayCosts().copy();
            payment.getCostParts().replaceAll(part -> part instanceof CostExiledMoveToGrave moving
                    ? run.new ScriptedProcess(moving, picks) : part);
            ability.setPayCosts(payment);
        }

        @Override
        public boolean playTrigger(Card host, WrappedAbility wrapper, boolean isMandatory) {
            // "As this creature enters, you may put two cards your opponents own from exile into their
            // owners' graveyards" is a trigger in Forge that uses no stack, and its AI decides whether
            // to pay. Vellum asks that first and then for the cards.
            Cost entering = wrapper.getWrappedAbility().getPayCosts();
            if (wrapper.getTrigger().isStatic() && entering != null && entering.hasSpecificCostType(CostExiledMoveToGrave.class)) {
                JsonObject may = run.takeFor(player, "may");
                if (may == null || !may.get("pick").getAsString().equals("Yes")) {
                    return false;
                }
                scriptProcess(wrapper.getWrappedAbility());
                return ComputerUtil.playNoStack(wrapper.getActivatingPlayer(), wrapper, getGame(), true);
            }
            boolean scripted = false;
            for (SpellAbility part = wrapper.getWrappedAbility(); part != null; part = part.getSubAbility()) {
                scripted |= part.usesTargeting();
            }
            Player chooser = targetChooser(wrapper);
            if (scripted && run.isAnswer(run.peekPastAsserts(), chooser, Set.of("Target", "TargetCount"))) {
                run.checkAsserts();
                run.playUnlessAdvancing();
                run.chooseTargets(chooser, wrapper.getWrappedAbility());
                return ComputerUtil.playNoStack(wrapper.getActivatingPlayer(), wrapper, getGame(), true);
            }
            return super.playTrigger(host, wrapper, isMandatory);
        }

        @Override
        public boolean playSaFromPlayEffect(SpellAbility spell) {
            JsonObject pick = offered != null ? offered : run.take(player, Set.of("CastOffer", "YesNo"), "cast " + spell);
            offered = null;
            if (pick == null) {
                // The yes to a madness offer was taken before the card is played, and Vellum asks for
                // the X of the madness cost next, before the spell's targets (CR 601.2b).
                JsonObject x = run.takeFollowing(player, Set.of("X"));
                if (x != null) {
                    spell.setXManaCostPaid(x.get("n").getAsInt());
                }
                if (x != null || run.isAnswer(run.peekPastAsserts(), player, Set.of("Target", "TargetCount"))) {
                    // The card was chosen from several, which took the cast offer's answer, and
                    // the script goes on to choose the spell's targets.
                    spell.setActivatingPlayer(player);
                    run.chooseTargets(player, spell);
                    return ComputerUtil.playStack(spell, player, getGame());
                }
                return super.playSaFromPlayEffect(spell);
            }
            String kind = pick.get("pick").getAsString();
            if (kind.equals("Done") || kind.equals("No") || kind.equals("Pass")) {
                return false;
            }
            spell.setActivatingPlayer(player);
            if (kind.equals("Cast")) {
                if (!Run.named(spell.getHostCard(), pick.get("card").getAsString())) {
                    throw new StepFailed("Forge offered " + spell + " for " + pick);
                }
                if (pick.has("cost")) {
                    String cost = pick.get("cost").getAsString();
                    List<OptionalCostValue> costs = Run.optionalCosts(spell, cost);
                    // Miracle is no optional cost: the spell its trigger offers already has
                    // the miracle cost in place of the mana cost.
                    boolean miracle = costs.isEmpty() && cost.equals("Miracle");
                    if (costs.size() != 1 && !miracle) {
                        throw new StepFailed("Forge does not offer one " + cost + " cost for " + spell);
                    }
                    if (!miracle) {
                        spell = forge.game.GameActionUtil.addOptionalCosts(spell, costs);
                    }
                }
                run.prepare(player, spell);
                run.taps = pick.getAsJsonArray("taps");
                floatTaps(spell);
            } else {
                // Vellum asks for the X of the cost the offer names, such as a suspend cost with an
                // {X}, before the spell's targets (CR 601.2b).
                JsonObject x = run.takeFollowing(player, Set.of("X"));
                if (x != null) {
                    spell.setXManaCostPaid(x.get("n").getAsInt());
                }
                run.chooseTargets(player, spell);
            }
            boolean played = ComputerUtil.playStack(spell, player, getGame());
            if (kind.equals("Cast") && !played) {
                throw new StepFailed("Forge could not cast " + spell + " from the offer");
            }
            return played;
        }

        /**
         * Forge's AI reconsiders a spell it has spliced onto and declines it if it would not play
         * it (`ComputerUtil.handlePlayingSpellAbility`), but the script has chosen the cast, so
         * the player is not an AI while it is played.
         */
        @Override
        public boolean isAI() {
            return !run.splicedCast && super.isAI();
        }

        /** The cards the script splices onto the spell being cast, in the order it picked them. */
        @Override
        public List<Card> chooseCardsForSplice(SpellAbility sa, List<Card> cards) {
            List<Card> picked = new ArrayList<>();
            for (String name : run.splicing) {
                for (Card card : cards) {
                    if (card.getName().equals(name) && !picked.contains(card)) {
                        picked.add(card);
                        break;
                    }
                }
            }
            run.splicing = List.of();
            return picked;
        }

        @Override
        public List<OptionalCostValue> chooseOptionalCosts(SpellAbility chosen, List<OptionalCostValue> values) {
            return new ArrayList<>(); // the script's optional costs are added when it casts
        }

        @Override
        public int chooseNumberForKeywordCost(SpellAbility sa, Cost cost,
                forge.game.keyword.KeywordInterface keyword, String prompt, int max) {
            if (run.conspirePayment != null && keyword.getOriginal().startsWith("Replicate")) {
                cost.getCostParts().replaceAll(part -> part instanceof CostTapType tap
                        ? run.new ScriptedReplicateTap(tap) : part);
            }
            if (run.pendingReplicate != null) {
                int times = run.pendingReplicate;
                run.pendingReplicate = null;
                return times;
            }
            JsonObject pick = run.takeRepeatedCount(player);
            if (pick != null) {
                return pick.get("n").getAsInt();
            }
            return 0;
        }

        @Override
        public void orderAndPlaySimultaneousSa(List<SpellAbility> sas) {
            List<SpellAbility> remaining = new ArrayList<>(super.orderSimultaneousSa(sas));
            if (run.isAnswerFor(run.peekPastAsserts(), player, "copy-target-order")) {
                List<SpellAbility> ordered = new ArrayList<>();
                while (!remaining.isEmpty()) {
                    ordered.add(remaining.remove(nextCopy(remaining)));
                }
                // The stack is frozen while an ability resolves, and what is added to it then goes
                // on from the last added to the first (MagicStack.unfreezeStack).
                if (getGame().getStack().isFrozen()) {
                    Collections.reverse(ordered);
                }
                for (SpellAbility sa : ordered) {
                    super.orderAndPlaySimultaneousSa(List.of(sa));
                }
                return;
            }
            if (run.isAnswerFor(run.peekPastAsserts(), player, "copy-order")) {
                addCopiesInOrder(remaining);
                return;
            }
            while (!remaining.isEmpty()) {
                // Vellum chooses the next trigger and then its targets before ordering
                // the rest. Put each trigger on the stack before taking another choice.
                SpellAbility sa = remaining.remove(nextTrigger(remaining));
                if (sa.isTrigger() && !sa.isCopied()
                        && (scriptedTargets(sa) || run.scriptedModes(player, sa) || choosesEveryMode(sa))) {
                    run.checkAsserts();
                    if (run.mode == Run.Mode.RESOLVE && !run.onStack(run.resolving)) {
                        // The object a Resolve step waited on has resolved and its trigger, such
                        // as Thought-Knot Seer's, is going on the stack. Vellum's runner stops at
                        // the active player's next priority, with the trigger on the stack, so
                        // keep that stop: leaving Resolve mode here would let a player who can
                        // only pass run the game on to a later turn.
                        run.stopped = true;
                    }
                    run.playUnlessAdvancing();
                    // A modal trigger's controller chooses its modes and then their targets as
                    // it is put on the stack, and it is removed if none is chosen (CR 603.3c).
                    if (sa.getApi() == ApiType.Charm && !CharmEffect.makeChoices(sa)) {
                        continue;
                    }
                    run.chooseTargets(targetChooser(sa), sa);
                    ComputerUtil.playStack(sa, player, getGame());
                } else if (sa.isCopied() && sa.isMayChooseNewTargets() && scriptedTargets(sa)) {
                    // A copy whose controller may choose new targets (CR 707.10c): the script's
                    // answers, one for each target, as Vellum asks them as the copy is made.
                    run.checkAsserts();
                    run.playUnlessAdvancing();
                    run.stopped = false;
                    moveCopyToStackZone(sa);
                    chooseCopyTargets(sa);
                    getGame().getStack().add(sa);
                } else if (sa.isCopied() && sa.getApi() == ApiType.Charm && !targets(sa)) {
                    // A copy has the modes chosen for the original (CR 707.10), and with no targets
                    // there is nothing to choose for it. Forge's AI would choose its modes again
                    // (CharmAi) as it looks for new targets.
                    moveCopyToStackZone(sa);
                    getGame().getStack().add(sa);
                } else if (!sa.isCopied() && sa instanceof WrappedAbility wrapped
                        && wrapped.getWrappedAbility().getPayCosts() != null
                        && wrapped.getWrappedAbility().getPayCosts().getCostParts().stream()
                                .anyMatch(part -> part instanceof CostForage || part instanceof CostExiledMoveToGrave)) {
                    // Forge's AI leaves a trigger whose cost it would not pay off the stack.
                    // Whether to forage, or to put exiled cards into their owners' graveyards, is
                    // asked as the trigger resolves. Its only target was chosen without a question.
                    if (run.mode == Run.Mode.RESOLVE && !run.onStack(run.resolving)) {
                        // Stop at the next priority with the trigger on the stack, as above.
                        run.stopped = true;
                    }
                    run.chooseTargets(player, sa);
                    ComputerUtil.playStack(sa, player, getGame());
                } else if (sa.isTrigger() && !sa.isCopied() && sa.getApi() == ApiType.MustBlock
                        && !sa.usesTargeting() && !sa.hasParam("Choices")) {
                    // Magnetic Web's "all creatures with magnet counters on them block that
                    // creature": Forge's AI calls a block requirement with no target unplayable
                    // and drops the mandatory trigger (CR 603.3).
                    getGame().getStack().add(sa);
                } else {
                    super.orderAndPlaySimultaneousSa(List.of(sa));
                }
            }
        }

        /** Whether any part of `sa`, such as a mode chosen for it, has targets. */
        private static boolean targets(SpellAbility sa) {
            for (SpellAbility part = sa; part != null; part = part.getSubAbility()) {
                if (part.usesTargeting()) {
                    return true;
                }
            }
            return false;
        }

        private void moveCopyToStackZone(SpellAbility copy) {
            if (!copy.isSpell()) {
                return;
            }
            if (!copy.getHostCard().isInZone(ZoneType.Stack)) {
                copy.setHostCard(getGame().getAction().moveToStack(copy.getHostCard(), copy));
            } else {
                getGame().getStackZone().add(copy.getHostCard());
            }
        }

        private void chooseCopyTargets(SpellAbility copy) {
            if (run.isAnswerFor(run.peekPastAsserts(), player, "retarget")) {
                copy.setupNewTargets(player);
            } else {
                run.chooseTargets(player, copy);
            }
        }

        /**
         * Puts the copies of several spells on the stack in the order the script chooses (CR
         * 405.3), the first chosen lowest. Vellum names the spell to copy next and then that copy's
         * targets, and asks while two or more spells have copies left to make. Forge never asks the
         * order.
         */
        private void addCopiesInOrder(List<SpellAbility> remaining) {
            List<SpellAbility> ordered = new ArrayList<>();
            while (!remaining.isEmpty()) {
                SpellAbility copy = remaining.remove(nextCopiedSpell(remaining));
                moveCopyToStackZone(copy);
                if (copy.isMayChooseNewTargets() && scriptedTargets(copy)) {
                    chooseCopyTargets(copy);
                }
                ordered.add(copy);
            }
            // What is added to a frozen stack goes on from the last added to the first
            // (MagicStack.unfreezeStack), but for a copy that goes on it at once
            // (CopySpellAbilityEffect).
            if (getGame().getStack().isFrozen()
                    && ordered.stream().noneMatch(copy -> copy.hasParam("IgnoreFreeze"))) {
                Collections.reverse(ordered);
            }
            for (SpellAbility copy : ordered) {
                getGame().getStack().add(copy);
            }
        }

        /** The place in `remaining` of the copy of the spell that the script copies next. */
        private int nextCopiedSpell(List<SpellAbility> remaining) {
            if (remaining.stream().map(copy -> copy.getHostCard().getName()).distinct().count() < 2) {
                return 0;
            }
            JsonObject pick = run.takeFor(player, "copy-order");
            if (pick == null) {
                throw new StepFailed("The script does not say which spell to copy next among " + remaining);
            }
            String name = pick.get("card").getAsString();
            for (int i = 0; i < remaining.size(); i++) {
                if (Run.named(remaining.get(i).getHostCard(), name)) {
                    return i;
                }
            }
            throw new StepFailed("No copy of " + name + " among " + remaining);
        }

        /**
         * Whether `sa` is a modal ability that must choose each of its modes once, as "If it was
         * kicked, choose both instead" does. Vellum asks for its targets alone.
         */
        private static boolean choosesEveryMode(SpellAbility sa) {
            if (sa.getApi() != ApiType.Charm || sa.hasParam("CanRepeatModes")
                    || sa.hasParam("MinCharmNum")) {
                return false;
            }
            int modes = sa.getAdditionalAbilityList("Choices").size();
            return modes > 1 && modes == AbilityUtils.calculateAmount(sa.getHostCard(),
                    sa.getParamOrDefault("CharmNum", "1"), sa);
        }

        /**
         * Whether `host` is the effect that a card named `name` left in the command zone. Vellum
         * names an emblem for the card that gives it, as "Ob Nixilis Reignited Emblem".
         */
        private static boolean madeBy(Card host, String name) {
            if (!host.isImmutable() || host.getEffectSource() == null) {
                return false;
            }
            String maker = name.endsWith(" Emblem") ? name.substring(0, name.length() - " Emblem".length()) : name;
            return Run.named(host.getEffectSource(), maker);
        }

        /**
         * Which of the copies of one spell goes on the stack next (CR 405.3), where each copy has a
         * target of its own: Vellum names the target. It does not ask while the targets are alike.
         */
        private int nextCopy(List<SpellAbility> remaining) {
            JsonObject pick = remaining.size() < 2 ? null : run.takeFor(player, "copy-target-order");
            if (pick == null) {
                return 0;
            }
            String target = pick.get("card").getAsString();
            for (int i = 0; i < remaining.size(); i++) {
                for (SpellAbility part = remaining.get(i); part != null; part = part.getSubAbility()) {
                    Card card = part.usesTargeting() ? part.getTargets().getFirstTargetedCard() : null;
                    if (card != null && Run.named(card, target)) {
                        return i;
                    }
                }
            }
            throw new StepFailed("No copy that targets " + target + " among " + remaining);
        }

        int nextTrigger(List<SpellAbility> remaining) {
            if (remaining.size() == 1) {
                return 0;
            }
            JsonObject pick = run.take(player, Set.of("TriggerOrder"), "order " + remaining);
            if (pick == null) {
                return 0;
            }
            boolean byCard = pick.get("pick").getAsString().equals("Card");
            String card = pick.get("card").getAsString();
            List<SpellAbility> matches = remaining.stream()
                    .filter(sa -> sa.isTrigger() && (Run.named(sa.getHostCard(), card) || madeBy(sa.getHostCard(), card)))
                    .filter(sa -> {
                        if (byCard) {
                            return true;
                        }
                        var trigger = sa.getTrigger();
                        if (pick.has("keyword")) {
                            return trigger.getKeyword() != null
                                    && trigger.getKeyword().getKeyword().name()
                                            .equalsIgnoreCase(pick.get("keyword").getAsString());
                        }
                        boolean batched = pick.has("batched_trigger");
                        String text = triggerText(pick.get("text").getAsString(), batched);
                        String namedText = triggerText(pick.get("named_text").getAsString(), batched);
                        String description = triggerText(trigger.toString(), batched);
                        return description.startsWith(text) || description.startsWith(namedText);
                    })
                    .toList();
            if (matches.isEmpty()) {
                throw new StepFailed("No trigger matching " + pick + " among " + remaining);
            }
            SpellAbility first = matches.get(0);
            // Select the first instance when one printed ability on this source triggered
            // more than once. A selector matching different abilities is still ambiguous.
            if (!byCard && matches.stream().anyMatch(sa -> !first.getHostCard().equals(sa.getHostCard())
                    || !first.getTrigger().toString().equals(sa.getTrigger().toString()))) {
                throw new StepFailed("Different trigger abilities match " + pick + " among " + remaining);
            }
            return remaining.indexOf(first);
        }

        // Forge can describe a printed “Whenever” trigger with “When”. An ability word or a flavor
        // word before the trigger, "Three Autostubs — Whenever", is left out.
        private static String triggerText(String text, boolean batched) {
            String lower = text.toLowerCase(Locale.ROOT)
                    .replaceFirst("^[^—.]+ — (?=(?:when|whenever|at) )", "");
            if (batched) {
                lower = lower.strip().replaceAll("\\s+", " ");
            }
            String whenever = "whenever ";
            return lower.startsWith(whenever) ? "when " + lower.substring(whenever.length()) : lower;
        }

        /**
         * Who chooses the targets of `sa`: its controller, unless its script names another player,
         * as "that player puts a flood counter on target land they control of their choice" does.
         */
        Player targetChooser(SpellAbility sa) {
            SpellAbility named = sa instanceof WrappedAbility wrapper ? wrapper.getWrappedAbility() : sa;
            // A copy's controller chooses its new targets (CR 707.10c).
            if (!sa.isCopied() && named.hasParam("TargetingPlayer")) {
                PlayerCollection players = AbilityUtils.getDefinedPlayers(
                        named.getHostCard(), named.getParam("TargetingPlayer"), named);
                if (players.size() == 1) {
                    return players.get(0);
                }
            }
            return player;
        }

        boolean scriptedTargets(SpellAbility sa) {
            boolean targets = false;
            for (SpellAbility part = sa; part != null; part = part.getSubAbility()) {
                targets |= part.usesTargeting();
            }
            return targets && run.isAnswer(run.peekPastAsserts(), targetChooser(sa), Set.of("Target", "TargetCount"));
        }

        @Override
        public boolean addKeywordCost(SpellAbility sa, Cost cost, forge.game.keyword.KeywordInterface keyword, String prompt) {
            if (sa.isHarmonize()) {
                return harmonizeTap != null;
            }
            boolean wanted = run.keywordCost != null && keyword.getOriginal().startsWith(run.keywordCost);
            if (wanted) {
                run.keywordCost = null;
                if (run.conspirePayment != null && keyword.getOriginal().startsWith("Conspire")) {
                    cost.getCostParts().replaceAll(part -> part instanceof CostTapType tap
                            ? run.new ScriptedConspire(tap) : part);
                }
                if (run.sacrificePayment != null) {
                    // Casualty's sacrifice is added to a copy of the spell, after the script's
                    // picks were attached to the original, so attach them to this cost too.
                    cost.getCostParts().replaceAll(part -> part instanceof CostSacrifice sac && !sac.payCostFromSource()
                            ? run.new ScriptedSacrifice(sac, run.sacrificePayment) : part);
                }
            }
            return wanted;
        }

        /**
         * Consumes Vellum's choice of zones for a search, and no other `Mode` answer: Forge also
         * asks for a zone change where Vellum's next choice is something else, such as Learn's.
         */
        private void takeSearchZone() {
            if (run.isAnswerFor(run.peekPastAsserts(), player, "search-zone")) {
                run.take(player, Set.of("Mode"), "search-zone");
            }
        }

        /** Whether `step` ends a search with no card. */
        private boolean stopsSearching(JsonObject step) {
            return run.isAnswerFor(step, player, "search")
                    && step.getAsJsonObject("pick").get("pick").getAsString().equals("Done");
        }

        @Override
        public Card chooseSingleCardForZoneChange(ZoneType destination, List<ZoneType> origin, SpellAbility sa, CardCollection fetchList, DelayedReveal delayedReveal, String selectPrompt, boolean isOptional, Player decider) {
            if (isOptional && searchStopped(sa)) {
                stoppedSearch = sa;
                return null;
            }
            boolean agreed = sa != null && movesOnlyCard == sa;
            movesOnlyCard = null;
            if (agreed && fetchList.size() == 1) {
                return fetchList.get(0);
            }
            // Vellum asks which zones of a "library and/or graveyard" search first; Forge
            // searches them all.
            takeSearchZone();
            // Learn: Forge asks for one card, a Lesson from the sideboard or a card of the hand to
            // discard, or none. Vellum asks for the mode first (0 a Lesson, 1 a discard, 2 nothing)
            // and then for the card, so the mode picks which answer is the card.
            if (sa != null && sa.getApi() == ApiType.Learn) {
                JsonObject mode = run.take(player, Set.of("Mode"), "learn");
                if (mode != null && mode.has("n") && mode.get("n").getAsInt() == 2) {
                    return null;
                }
            }
            // Forge takes a match in a graveyard or a hand for one that must be found, though a card
            // of a stated quality never must (CR 701.23b), so a search for one of each asks.
            // Forge also makes a search of a stated quality find one, so where the script stops
            // without a card (CR 701.23b), it may too.
            boolean mayStop = isOptional || run.isAnswerFor(run.peekPastAsserts(), player, "search-pair")
                    || stopsSearching(run.peekPastAsserts());
            List<Card> picked = pickMany(List.copyOf(fetchList), mayStop ? 0 : 1, 1, "move " + selectPrompt);
            if (!mayStop && fetchList.size() == 1 && sa != null && sa.hasParam("OriginAlternative")) {
                // Forge must find a card that is in the graveyard, where Vellum's player may find none,
                // so `pickMany` took the only one without its answer.
                run.takeFor(player, "search");
            }
            if (picked == null) {
                return super.chooseSingleCardForZoneChange(destination, origin, sa, fetchList, delayedReveal, selectPrompt, isOptional, decider);
            }
            if (picked.isEmpty()) {
                stoppedSearch = sa;
                return null;
            }
            return picked.get(0);
        }

        /** The zone change whose one card the player's yes just chose ({@link #confirmAction}). */
        private SpellAbility movesOnlyCard;

        /** The zone change in which the player last ended a search with cards left to find. */
        private SpellAbility stoppedSearch;

        /**
         * Whether the player ended the search `sa` goes on with. "Search its owner's graveyard,
         * hand, and library" is one search in Vellum and three abilities in a row in Forge, one
         * for each zone, so ending it in one zone ends it in the rest. A further search that
         * Vellum does ask about has its own answer next in the script.
         */
        private boolean searchStopped(SpellAbility sa) {
            return stoppedSearch != null && sa != null && stoppedSearch != sa
                    && stoppedSearch.getRootAbility() == sa.getRootAbility()
                    && !run.isAnswerFor(run.peekPastAsserts(), player, "search")
                    // One for each of several kinds is also one search in Vellum: finding none
                    // of one kind leaves the picks of the others.
                    && !run.isAnswerFor(run.peekPastAsserts(), player, "search-pair");
        }

        @Override
        public List<Card> chooseCardsForZoneChange(ZoneType destination, List<ZoneType> origin, SpellAbility sa, CardCollection fetchList, int min, int max, DelayedReveal delayedReveal, String selectPrompt, Player decider) {
            if (min == 0 && searchStopped(sa)) {
                return new ArrayList<>();
            }
            takeSearchZone();
            List<Card> picked = pickMany(List.copyOf(fetchList), min, max, "move " + selectPrompt);
            if (picked != null && picked.size() < Math.min(max, fetchList.size())) {
                stoppedSearch = sa;
            }
            return picked != null ? picked : super.chooseCardsForZoneChange(destination, origin, sa, fetchList, min, max, delayedReveal, selectPrompt, decider);
        }

        @Override
        public Map<Card, forge.card.mana.ManaCostShard> chooseCardsForConvokeOrImprovise(SpellAbility sa, forge.card.mana.ManaCost manaCost, CardCollectionView untapped, boolean artifacts, boolean creatures, Integer maxReduction) {
            String purpose = creatures ? "convoke" : "improvise";
            if (!(artifacts && creatures) && run.isAnswerFor(run.peekPastAsserts(), player, purpose)) {
                run.checkAsserts();
                Map<Card, forge.card.mana.ManaCostShard> tapped = new java.util.LinkedHashMap<>();
                List<Card> remaining = new ArrayList<>(untapped);
                var colors = List.of(forge.card.mana.ManaCostShard.WHITE, forge.card.mana.ManaCostShard.BLUE,
                        forge.card.mana.ManaCostShard.BLACK, forge.card.mana.ManaCostShard.RED,
                        forge.card.mana.ManaCostShard.GREEN);
                Map<forge.card.mana.ManaCostShard, Integer> owed = new java.util.HashMap<>();
                var symbols = new ArrayList<>(colors);
                for (var shard : forge.card.mana.ManaCostShard.values()) {
                    if (Integer.bitCount(shard.getColorMask()) == 2 && manaCost.getShardCount(shard) > 0) {
                        symbols.add(shard);
                    }
                }
                for (var symbol : symbols) {
                    owed.put(symbol, manaCost.getShardCount(symbol));
                }
                for (JsonObject pick = run.takeFollowingFor(player, purpose); pick != null; pick = run.takeFollowingFor(player, purpose)) {
                    if (pick.get("pick").getAsString().equals("Done")) {
                        break;
                    }
                    Card card = (Card) run.resolvePick(pick, remaining);
                    remaining.remove(card);
                    var shard = forge.card.mana.ManaCostShard.GENERIC;
                    if (creatures) {
                        int pair = pick.has("convoke_pair") ? pick.get("convoke_pair").getAsInt() : 0;
                        String color = pick.has("convoke_color") ? pick.get("convoke_color").getAsString() : "";
                        for (var symbol : symbols) {
                            if (owed.get(symbol) > 0 && card.getColor().hasAnyColor(symbol.getColorMask())
                                    && (pair == 0 || symbol.getColorMask() == pair)
                                    && (color.isEmpty() || symbol.name().equalsIgnoreCase(color))) {
                                shard = symbol;
                                owed.put(symbol, owed.get(symbol) - 1);
                                break;
                            }
                        }
                        if (shard == forge.card.mana.ManaCostShard.GENERIC && (pair != 0 || !color.isEmpty())) {
                            throw new StepFailed("no remaining convoke symbol for " + pick);
                        }
                    }
                    tapped.put(card, shard);
                }
                return tapped;
            }
            if (run.probingCast) {
                // Forge's AI keeps back the creatures it would rather attack with, though the
                // question is whether a payment exists. A source of mana is left to make its
                // mana, because nothing is really tapped here and one would pay twice.
                List<Card> able = new ArrayList<>();
                for (Card card : untapped) {
                    if (card.getManaAbilities().stream().noneMatch(SpellAbility::canPlay)) {
                        able.add(card);
                    }
                }
                return forge.ai.ComputerUtilMana.getConvokeOrImproviseFromList(manaCost, able, artifacts, creatures);
            }
            boolean asked = run.isAnswerFor(run.peekPastAsserts(), player, "waterbend");
            if (artifacts && creatures && !asked && !sa.isSpell()) {
                // Forge asks this too as it checks whether a waterbend cost can be paid at all, and
                // its AI leaves out the creatures it would rather attack with, so a payment that
                // exists would not be offered (Waterbending Lesson's "unless you waterbend {2}").
                // A source of mana is left to make its mana, which Forge counts apart: while it
                // checks, no permanent is really tapped, and one would pay twice.
                List<Card> able = new ArrayList<>();
                for (Card card : untapped) {
                    if (card.getManaAbilities().stream().noneMatch(SpellAbility::canPlay)) {
                        able.add(card);
                    }
                }
                if (maxReduction != null && able.size() > maxReduction) {
                    able = new ArrayList<>(able.subList(0, maxReduction));
                }
                return forge.ai.ComputerUtilMana.getConvokeOrImproviseFromList(manaCost, able, true, true);
            }
            // A spell's waterbend cost Vellum asked nothing about taps only what it had to.
            if (!asked && !(artifacts && creatures)) {
                return super.chooseCardsForConvokeOrImprovise(sa, manaCost, untapped, artifacts, creatures, maxReduction);
            }
            if (asked) {
                run.checkAsserts();
            }
            Map<Card, forge.card.mana.ManaCostShard> tapped = new java.util.LinkedHashMap<>();
            List<Card> remaining = new ArrayList<>(untapped);
            for (JsonObject pick = run.takeFollowingFor(player, "waterbend"); pick != null && pick.get("pick").getAsString().equals("Card"); pick = run.takeFollowingFor(player, "waterbend")) {
                Card card = (Card) run.resolvePick(pick, remaining);
                remaining.remove(card);
                tapped.put(card, forge.card.mana.ManaCostShard.GENERIC);
            }
            // Vellum taps one more while mana could not pay the rest without it: it offers the
            // only way left without asking. A source gives the most that one of its mana abilities
            // makes, as City of Traitors gives two.
            // The scripted taps have already put their mana in the pool.
            int mana = player.getManaPool().totalMana();
            for (Card card : player.getCardsIn(ZoneType.Battlefield)) {
                if (card.isUntapped() && !tapped.containsKey(card)) {
                    int most = 0;
                    for (SpellAbility ability : card.getManaAbilities()) {
                        most = Math.max(most, Math.max(1, ability.amountOfManaGenerated(true)));
                    }
                    mana += most;
                }
            }
            int left = manaCost.getGenericCost() - tapped.size();
            if (maxReduction != null) {
                left = Math.min(left, maxReduction - tapped.size());
            }
            // Mana also pays the colored symbols.
            int unpaid = manaCost.getCMC() - tapped.size() - mana;
            for (int i = 0; i < Math.min(left, unpaid) && i < remaining.size(); i++) {
                tapped.put(remaining.get(i), forge.card.mana.ManaCostShard.GENERIC);
            }
            return tapped;
        }
    }
}
