package com.playvellum

import android.content.Context
import android.graphics.Color
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.view.Gravity
import android.view.KeyEvent
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.widget.EditText
import android.widget.FrameLayout

/**
 * An invisible native text field behind a field the library draws, so editing it on Android shows
 * the soft keyboard and sends its full contents to `Native.text` and Return to `Native.key`.
 */
internal class TextEntry(
    context: Context,
    private val onText: (String) -> Unit,
    private val onEnter: () -> Unit,
) {
    val view: EditText = EditText(context)
    private val imm = context.getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager
    private var guardingTextChange = false

    init {
        view.background = null
        view.setTextColor(Color.TRANSPARENT)
        view.setHintTextColor(Color.TRANSPARENT)
        view.isCursorVisible = false
        view.alpha = 0.01f
        view.gravity = Gravity.TOP or Gravity.START
        view.inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        view.imeOptions = EditorInfo.IME_ACTION_DONE or EditorInfo.IME_FLAG_NO_EXTRACT_UI
        view.isSingleLine = true
        view.isFocusable = true
        view.isFocusableInTouchMode = true
        view.setOnTouchListener { _, _ -> false }

        view.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
            override fun afterTextChanged(s: Editable?) {
                if (guardingTextChange) return
                onText(s?.toString() ?: "")
            }
        })

        view.setOnEditorActionListener { _, actionId, event ->
            if (actionId == EditorInfo.IME_ACTION_DONE ||
                actionId == EditorInfo.IME_ACTION_GO ||
                actionId == EditorInfo.IME_ACTION_SEND ||
                (event?.keyCode == KeyEvent.KEYCODE_ENTER && event.action == KeyEvent.ACTION_DOWN)
            ) {
                onEnter()
                true
            } else {
                false
            }
        }

        view.setOnKeyListener { _, keyCode, event ->
            if (keyCode == KeyEvent.KEYCODE_ENTER && event.action == KeyEvent.ACTION_DOWN) {
                onEnter()
                true
            } else {
                false
            }
        }
    }

    /**
     * Shows the soft keyboard for a field at `(x, y, width, height)` in points, holding `text`.
     * A field that is already being edited keeps the keyboard and updates its text only if it
     * differs.
     */
    fun begin(text: String, x: Float, y: Float, width: Float, height: Float, density: Float) {
        val params = view.layoutParams as? FrameLayout.LayoutParams
            ?: FrameLayout.LayoutParams(
                (width * density).toInt().coerceAtLeast(1),
                (height * density).toInt().coerceAtLeast(1),
            )
        params.leftMargin = (x * density).toInt()
        params.topMargin = (y * density).toInt()
        params.width = (width * density).toInt().coerceAtLeast(1)
        params.height = (height * density).toInt().coerceAtLeast(1)
        view.layoutParams = params

        if (view.text.toString() != text) {
            guardingTextChange = true
            view.setText(text)
            view.setSelection(text.length)
            guardingTextChange = false
        }
        if (!view.hasFocus()) {
            view.requestFocus()
        }
        imm.showSoftInput(view, InputMethodManager.SHOW_IMPLICIT)
    }

    fun end() {
        imm.hideSoftInputFromWindow(view.windowToken, 0)
        if (view.hasFocus()) {
            view.clearFocus()
        }
    }
}
