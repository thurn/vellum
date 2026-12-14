package com.playvellum

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.view.MotionEvent
import android.view.SurfaceView
import kotlin.math.hypot

/**
 * Maps Android's pointer ids to Vellum's touch ids, which start at one, and detects a three-finger
 * long press (1.5s, < 10dp movement) to open the debug console without forwarding those touches as
 * presses.
 */
internal class Touches(
    context: Context,
    private val send: (id: Int, phase: Int, x: Float, y: Float) -> Unit,
    private val openConsole: () -> Unit,
) : SurfaceView(context) {
    private val ids = mutableMapOf<Int, Int>()
    private val activePoints = mutableMapOf<Int, Pair<Float, Float>>()
    private val holdStarts = mutableMapOf<Int, Pair<Float, Float>>()
    private var holdActive = false
    private val handler = Handler(Looper.getMainLooper())
    private var holdRunnable: Runnable? = null

    override fun onTouchEvent(event: MotionEvent): Boolean {
        val scale = resources.displayMetrics.density
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                val index = event.actionIndex
                val pointerId = event.getPointerId(index)
                val x = event.getX(index) / scale
                val y = event.getY(index) / scale
                if (!holdActive && ids.size + 1 >= 3) {
                    holdActive = true
                    for ((existingPointer, vellumId) in ids) {
                        val (px, py) = activePoints[existingPointer] ?: (0f to 0f)
                        send(vellumId, Native.PHASE_CANCEL, px, py)
                        holdStarts[existingPointer] = px to py
                    }
                    ids.clear()
                    activePoints.clear()
                    holdStarts[pointerId] = x to y
                    scheduleHoldIfThree()
                    return true
                }
                if (holdActive) {
                    holdStarts[pointerId] = x to y
                    cancelHoldTimer()
                    return true
                }
                val id = (1..255).firstOrNull { it !in ids.values } ?: return true
                ids[pointerId] = id
                activePoints[pointerId] = x to y
                send(id, Native.PHASE_DOWN, x, y)
            }
            MotionEvent.ACTION_MOVE -> {
                if (holdActive) {
                    for (index in 0 until event.pointerCount) {
                        val start = holdStarts[event.getPointerId(index)] ?: continue
                        val x = event.getX(index) / scale
                        val y = event.getY(index) / scale
                        if (hypot(x - start.first, y - start.second) >= MAX_MOVEMENT_DP) {
                            cancelHoldTimer()
                        }
                    }
                    return true
                }
                for (index in 0 until event.pointerCount) {
                    val pointerId = event.getPointerId(index)
                    activePoints[pointerId] = (event.getX(index) / scale) to (event.getY(index) / scale)
                    send(event, index, Native.PHASE_MOVE)
                }
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> {
                val index = event.actionIndex
                val pointerId = event.getPointerId(index)
                if (holdActive) {
                    cancelHoldTimer()
                    holdStarts.remove(pointerId)
                    if (holdStarts.isEmpty()) holdActive = false
                    return true
                }
                send(event, index, Native.PHASE_UP)
                ids.remove(pointerId)
                activePoints.remove(pointerId)
            }
            MotionEvent.ACTION_CANCEL -> {
                if (holdActive) {
                    cancelHoldTimer()
                    holdStarts.clear()
                    holdActive = false
                    return true
                }
                for (index in 0 until event.pointerCount) send(event, index, Native.PHASE_CANCEL)
                ids.clear()
                activePoints.clear()
            }
        }
        return true
    }

    private fun scheduleHoldIfThree() {
        cancelHoldTimer()
        if (holdStarts.size != 3) return
        val runnable = Runnable {
            holdRunnable = null
            openConsole()
        }
        holdRunnable = runnable
        handler.postDelayed(runnable, HOLD_MS)
    }

    private fun cancelHoldTimer() {
        holdRunnable?.let { handler.removeCallbacks(it) }
        holdRunnable = null
    }

    private fun send(event: MotionEvent, index: Int, phase: Int) {
        val id = ids[event.getPointerId(index)] ?: return
        val scale = resources.displayMetrics.density
        send(id, phase, event.getX(index) / scale, event.getY(index) / scale)
    }

    private companion object {
        const val HOLD_MS = 1500L
        const val MAX_MOVEMENT_DP = 10f
    }
}
