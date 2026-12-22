// The Android host passes Android events to the Rust client and schedules its next frame.

package com.playvellum

import android.app.Activity
import android.app.ActivityManager
import android.content.ComponentCallbacks2
import android.content.Intent
import android.content.res.Configuration
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.provider.Settings
import android.system.Os
import android.util.Log
import android.view.Choreographer
import android.view.Surface
import android.view.SurfaceHolder
import android.view.View
import android.view.WindowInsets
import android.view.WindowManager
import android.widget.FrameLayout
import android.window.OnBackInvokedDispatcher

/** The Rust library can call wake from any thread. Pending inputs share one main-thread wake. */
class Waker(private val requestFrame: Runnable) {
    private val handler = Handler(Looper.getMainLooper())
    private var posted = false

    @Synchronized
    fun wake() {
        if (posted) return
        posted = true
        handler.post {
            synchronized(this) { posted = false }
            requestFrame.run()
        }
    }
}

/**
 * The library's app, one for the process: the header's app is never freed, and an activity
 * Android recreates (after a locale change, say) must keep the game in progress rather than
 * start a second one beside it. The waker asks whichever activity is current for a frame.
 */
private object Library {
    var app = 0L
    var activity: MainActivity? = null
    val waker = Waker { activity?.requestFrame() }
}

class MainActivity : Activity(), SurfaceHolder.Callback, Choreographer.FrameCallback {
    private val app get() = Library.app
    private var currentSurface: SurfaceHolder? = null
    private var width = 0
    private var height = 0
    private var insets = SafeInsets()
    private var lastRate = 0f
    private var resumed = false
    private var framePending = false
    private var frameDelayed = false
    private var traceFrames = false
    private var callbackCount = 0L
    private val rect = FloatArray(4)
    private lateinit var requests: PlatformRequests
    /** The PowerManager.OnThermalStatusChangedListener of API 29 and later, while registered. */
    private var thermalListener: Any? = null
    private val choreographer by lazy { Choreographer.getInstance() }

    @Suppress("DEPRECATION") // Keep the window and display calls for API 24.
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val fixture = intent.getStringExtra("fixture")
        val standIn = if (BuildConfig.DEBUG) intent.getStringExtra("standIn") else null
        val standInDeck = if (BuildConfig.DEBUG) intent.getStringExtra("standInDeck") else null
        val standInOpponent =
            if (BuildConfig.DEBUG) intent.getStringExtra("standInOpponent") else null
        val standInSeed = if (BuildConfig.DEBUG) intent.getLongExtra("standInSeed", 0L) else 0L
        traceFrames = BuildConfig.DEBUG && intent.getBooleanExtra("traceFrames", false)
        val modes = windowManager.defaultDisplay.supportedModes
        val displayHz = modes.maxOfOrNull { it.refreshRate } ?: 60f
        Library.activity = this
        if (Library.app == 0L) {
            // The library keeps downloaded card scans under $XDG_CACHE_HOME. An Android app has
            // no writable home folder, so without this every scan fails to save and each card is
            // drawn as Vellum's text frame. An override already in the environment is kept.
            Os.setenv("XDG_CACHE_HOME", cacheDir.path, false)
            val recoveryReason = detectRecoveryReason(filesDir)
            recordPhoneLaunch(filesDir)
            val memory = ActivityManager.MemoryInfo()
            getSystemService(ActivityManager::class.java)?.getMemoryInfo(memory)
            Library.app = Native.create(
                fixture, filesDir.path, standIn, standInDeck, standInOpponent, standInSeed,
                displayHz, Library.waker, recoveryReason,
                "${Build.MANUFACTURER} ${Build.MODEL}", memory.totalMem,
            )
            if (Library.app != 0L) {
                Native.language(Library.app, java.util.Locale.getDefault().toLanguageTag())
            }
        }
        sendReduceMotion()
        sendInvite(intent)
        watchThermal()

        if (Build.VERSION.SDK_INT >= 30) {
            window.setDecorFitsSystemWindows(false)
        } else {
            window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
                View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
        }
        if (Build.VERSION.SDK_INT >= 28) {
            val attributes = window.attributes
            attributes.layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
            window.attributes = attributes
        }
        if (Build.VERSION.SDK_INT >= 33) {
            onBackInvokedDispatcher.registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT, ::sendBack,
            )
        }

        val view = Touches(this, ::sendTouch, ::openConsole)
        val textEntry = TextEntry(this, ::sendText, ::sendEnter)
        requests = PlatformRequests(this, view, textEntry)
        requests.registerTestReceiver(::perform)
        view.holder.addCallback(this)
        val root = FrameLayout(this)
        root.addView(textEntry.view, FrameLayout.LayoutParams(1, 1))
        root.addView(view, FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT,
        ))
        root.setOnApplyWindowInsetsListener { _, windowInsets ->
            val next = SafeInsets.from(windowInsets)
            val safeChanged = next.top != insets.top || next.right != insets.right ||
                next.bottom != insets.bottom || next.left != insets.left
            val keyboardChanged = next.keyboard != insets.keyboard
            insets = next
            if (safeChanged) {
                updateSurface()
            } else if (keyboardChanged) {
                updateKeyboard()
            }
            windowInsets
        }
        setContentView(root)
    }

    /** The activity is `singleTask`, so a `vellum://` link opened while it runs lands here. */
    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        sendInvite(intent)
    }

    /** Hands a `vellum://j/<code>` link the intent carries to the client. */
    private fun sendInvite(intent: Intent?) {
        val link = intent?.data ?: return
        if (app == 0L || intent.action != Intent.ACTION_VIEW || link.scheme != "vellum") return
        Native.invite(app, link.toString())
        requestFrame()
    }

    private fun detectRecoveryReason(dataDir: java.io.File): String? {
        if (intent.getBooleanExtra("recovery", false)) {
            return "asked"
        }
        val marker = java.io.File(dataDir, "recovery.json")
        if (marker.isFile) {
            return try {
                val reason = org.json.JSONObject(marker.readText()).optString("reason")
                if (reason.isNotEmpty()) reason else "asked"
            } catch (_: Exception) {
                "asked"
            }
        }
        val gameInProgress = java.io.File(dataDir, "game-in-progress")
        val launches = java.io.File(java.io.File(dataDir, "update"), "launches.json")
        if (gameInProgress.isFile && launches.isFile) {
            try {
                val list = org.json.JSONObject(launches.readText()).optJSONArray("launches")
                if (list != null && list.length() > 0) {
                    val last = list.getJSONObject(list.length() - 1)
                    if (!last.optBoolean("ran", false)) {
                        return "crash-loop"
                    }
                }
            } catch (_: Exception) {
                // Ignore corrupt launch log.
            }
        }
        return null
    }

    private fun recordPhoneLaunch(dataDir: java.io.File) {
        writeLaunchSteady(dataDir, false)
        android.os.Handler(android.os.Looper.getMainLooper()).postDelayed(
            { writeLaunchSteady(dataDir, true) },
            60_000L,
        )
    }

    private fun writeLaunchSteady(dataDir: java.io.File, ran: Boolean) {
        try {
            val dir = java.io.File(dataDir, "update")
            dir.mkdirs()
            val launches = java.io.File(dir, "launches.json")
            launches.writeText("{\"launches\":[{\"ran\":$ran}]}\n")
        } catch (_: Exception) {
            // Ignore launch log write errors.
        }
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        if (app != 0L) {
            Native.language(app, java.util.Locale.getDefault().toLanguageTag())
        }
        updateSurface()
    }

    override fun surfaceCreated(holder: SurfaceHolder) {}

    override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
        currentSurface = holder
        this.width = width
        this.height = height
        updateSurface()
    }

    private fun updateSurface() {
        val holder = currentSurface ?: return
        if (app == 0L || !resumed) return
        val scale = resources.displayMetrics.density
        // A preceding idle callback no longer describes this surface.
        if (traceFrames) Log.d("VellumFrames", "$callbackCount 0")
        Native.surface(
            app, holder.surface, width, height, scale,
            insets.top / scale, insets.right / scale, insets.bottom / scale, insets.left / scale,
        )
        Native.keyboard(app, insets.keyboard / scale)
        requestFrame()
    }

    private fun updateKeyboard() {
        if (app == 0L || !resumed) return
        val scale = resources.displayMetrics.density
        Native.keyboard(app, insets.keyboard / scale)
        requestFrame()
    }

    override fun surfaceDestroyed(holder: SurfaceHolder) {
        currentSurface = null
        lastRate = 0f
        stopFrames()
        if (app != 0L) {
            Native.surfaceLost(app)
            requests.trace("surface-lost")
        }
    }

    private fun stopFrames() {
        if (framePending) choreographer.removeFrameCallback(this)
        framePending = false
        frameDelayed = false
    }

    internal fun requestFrame() {
        if (!resumed || app == 0L || currentSurface == null || (framePending && !frameDelayed)) return
        if (framePending) choreographer.removeFrameCallback(this)
        framePending = true
        frameDelayed = false
        choreographer.postFrameCallback(this)
    }

    override fun doFrame(frameTimeNanos: Long) {
        framePending = false
        frameDelayed = false
        if (!resumed) return
        val holder = currentSurface ?: return
        val result = Native.frame(app, System.nanoTime())
        val hz = Float.fromBits(result[1].toInt())
        if (Build.VERSION.SDK_INT >= 30 && hz != lastRate) {
            holder.surface.setFrameRate(hz, Surface.FRAME_RATE_COMPATIBILITY_FIXED_SOURCE)
            lastRate = hz
        }

        while (true) {
            val kind = Native.nextRequest(app, rect)
            if (kind == -1) break
            perform(kind, rect, Native.requestText(app))
        }

        val wake = result[0]
        if (traceFrames) Log.d("VellumFrames", "${++callbackCount} $wake")
        when (wake) {
            -1L -> Unit
            0L -> requestFrame()
            else -> {
                val nanos = (wake - System.nanoTime()).coerceAtLeast(0L)
                val millis = (nanos + 999_999L) / 1_000_000L
                if (!framePending) {
                    framePending = true
                    frameDelayed = true
                    choreographer.postFrameCallbackDelayed(this, millis)
                }
            }
        }
    }

    private fun perform(kind: Int, rect: FloatArray, text: String?) {
        requests.perform(kind, rect, text)
    }

    private fun sendTouch(id: Int, phase: Int, x: Float, y: Float) {
        if (app == 0L || currentSurface == null) return
        Native.pointer(app, id, Native.POINTER_TOUCH, phase, x, y, Native.BUTTON_PRIMARY, 0f, 0f, 0)
        requestFrame()
    }

    private fun openConsole() {
        if (app == 0L) return
        Native.openConsole(app)
        requestFrame()
    }

    private fun sendText(text: String) {
        if (app == 0L) return
        Native.text(app, text)
        requestFrame()
    }

    private fun sendEnter() {
        if (app == 0L) return
        Native.key(app, Native.KEY_ENTER, Native.KEY_DOWN, 0)
        Native.key(app, Native.KEY_ENTER, Native.KEY_UP, 0)
        requestFrame()
    }

    private fun sendBack() {
        if (app == 0L) return
        Native.key(app, Native.KEY_BACK, Native.KEY_DOWN, 0)
        Native.key(app, Native.KEY_BACK, Native.KEY_UP, 0)
        requestFrame()
    }

    @Deprecated("Used for Back on Android 12 and earlier")
    override fun onBackPressed() = sendBack()

    override fun onPause() {
        super.onPause()
        resumed = false
        stopFrames()
        if (app != 0L) Native.lifecycle(app, Native.SUSPENDED)
    }

    override fun onResume() {
        super.onResume()
        resumed = true
        if (app != 0L) Native.lifecycle(app, Native.RESUMED)
        sendReduceMotion()
        updateSurface()
    }

    /** A zero animator duration scale is the player's "remove animations" setting. */
    private fun sendReduceMotion() {
        if (app == 0L) return
        val scale = Settings.Global.getFloat(
            contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f,
        )
        Native.reduceMotion(app, scale == 0f)
    }

    @Suppress("DEPRECATION") // These trim levels still reach the app on older Android versions.
    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        val threshold = if (resumed) {
            ComponentCallbacks2.TRIM_MEMORY_RUNNING_CRITICAL
        } else {
            ComponentCallbacks2.TRIM_MEMORY_COMPLETE
        }
        if (level >= threshold) lowMemory()
    }

    @Deprecated("Activity.onLowMemory is the call API 24 has")
    override fun onLowMemory() {
        super.onLowMemory()
        lowMemory()
    }

    /** Reports the thermal state now and whenever it changes. Android has it from API 29. */
    private fun watchThermal() {
        if (Build.VERSION.SDK_INT < 29) return
        val power = getSystemService(PowerManager::class.java) ?: return
        sendThermal(power.currentThermalStatus)
        val listener = PowerManager.OnThermalStatusChangedListener { sendThermal(it) }
        power.addThermalStatusListener(listener)
        thermalListener = listener
    }

    /** Folds Android's seven thermal statuses into the library's four states. */
    private fun sendThermal(status: Int) {
        if (app == 0L) return
        val state = when (status) {
            PowerManager.THERMAL_STATUS_NONE, PowerManager.THERMAL_STATUS_LIGHT ->
                Native.THERMAL_NOMINAL
            PowerManager.THERMAL_STATUS_MODERATE -> Native.THERMAL_FAIR
            PowerManager.THERMAL_STATUS_SEVERE -> Native.THERMAL_SERIOUS
            else -> Native.THERMAL_CRITICAL
        }
        Native.lifecycle(app, state)
    }

    private fun lowMemory() {
        if (app != 0L) Native.lifecycle(app, Native.LOW_MEMORY)
        requestFrame()
    }

    override fun onDestroy() {
        requests.unregisterTestReceiver()
        if (Build.VERSION.SDK_INT >= 29) {
            val listener = thermalListener as? PowerManager.OnThermalStatusChangedListener
            if (listener != null) {
                getSystemService(PowerManager::class.java)?.removeThermalStatusListener(listener)
            }
            thermalListener = null
        }
        if (Library.activity === this) Library.activity = null
        super.onDestroy()
    }
}

/** The largest obstruction on each edge, in pixels until the surface is reported. */
private data class SafeInsets(
    val top: Int = 0, val right: Int = 0, val bottom: Int = 0, val left: Int = 0,
    val keyboard: Int = 0,
) {
    companion object {
        @Suppress("DEPRECATION") // The per-edge getters are needed before API 30.
        fun from(insets: WindowInsets): SafeInsets {
            if (Build.VERSION.SDK_INT >= 30) {
                val edges = insets.getInsets(
                    WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout(),
                )
                val keyboard = insets.getInsets(WindowInsets.Type.ime()).bottom
                return SafeInsets(edges.top, edges.right, edges.bottom, edges.left, keyboard)
            }
            val cutout = if (Build.VERSION.SDK_INT >= 28) insets.displayCutout else null
            return SafeInsets(
                maxOf(insets.systemWindowInsetTop, cutout?.safeInsetTop ?: 0),
                maxOf(insets.systemWindowInsetRight, cutout?.safeInsetRight ?: 0),
                maxOf(insets.systemWindowInsetBottom, cutout?.safeInsetBottom ?: 0),
                maxOf(insets.systemWindowInsetLeft, cutout?.safeInsetLeft ?: 0),
            )
        }
    }
}
