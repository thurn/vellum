import UIKit

/// Overlays the content of the focused field. UIKit handles selection and sends the whole
/// text to the library after each edit, as `vellum_client_text` expects.
final class TextEntry: NSObject, UITextViewDelegate {
    let view = UITextView(frame: .zero)
    /// Called with the field's whole new contents.
    var onText: ((String) -> Void)?
    /// Called when Return submits a single-line field.
    var onEnter: (() -> Void)?

    override init() {
        super.init()
        view.delegate = self
        view.isHidden = true
        view.backgroundColor = .clear
        // AMETHYST_TEXT and AMETHYST_GLOW in data/design-tokens.json.
        view.textColor = UIColor(red: 244 / 255, green: 242 / 255, blue: 250 / 255, alpha: 1)
        view.tintColor = UIColor(red: 151 / 255, green: 117 / 255, blue: 1, alpha: 1)
        view.textContainerInset = .zero
        view.textContainer.lineFragmentPadding = 0
        view.contentInsetAdjustmentBehavior = .never
        view.autocorrectionType = .default
        view.autocapitalizationType = .sentences
    }

    /// Shows the field and its keyboard, or replaces the text in the active field.
    func begin(text: String, rect: CGRect, multiline: Bool, fontSize: CGFloat) {
        update(rect: rect, multiline: multiline, fontSize: fontSize)
        if view.text != text {
            view.text = text
            let end = (text as NSString).length
            view.selectedRange = NSRange(location: end, length: 0)
        }
        view.isHidden = false
        if !view.isFirstResponder {
            view.becomeFirstResponder()
        }
    }

    /// Follows the laid-out field while UIKit keeps the text and selection.
    func update(rect: CGRect, multiline: Bool, fontSize: CGFloat) {
        view.frame = rect
        if view.font?.pointSize != fontSize {
            view.font = .systemFont(ofSize: fontSize)
        }
        if view.isScrollEnabled != multiline {
            view.isScrollEnabled = multiline
        }
        let returnKey: UIReturnKeyType = multiline ? .default : .done
        if view.returnKeyType != returnKey {
            view.returnKeyType = returnKey
            view.reloadInputViews()
        }
    }

    func end() {
        if view.isFirstResponder {
            view.resignFirstResponder()
        }
        view.isHidden = true
    }

    func textViewDidChange(_ textView: UITextView) {
        onText?(textView.text)
    }

    func textView(
        _ textView: UITextView, shouldChangeTextIn range: NSRange, replacementText text: String
    ) -> Bool {
        guard text == "\n", textView.returnKeyType == .done else { return true }
        onEnter?()
        return false
    }
}

extension TableController {
    /// The height in points of the keyboard over the bottom of the view, or 0 while it is down.
    static func keyboardHeight(_ notification: Notification, in view: UIView) -> CGFloat {
        guard
            let frame = notification.userInfo?[UIResponder.keyboardFrameEndUserInfoKey] as? CGRect,
            let window = view.window
        else { return 0 }
        let local = view.convert(frame, from: window.screen.coordinateSpace)
        return max(0, view.bounds.maxY - local.minY)
    }
}
