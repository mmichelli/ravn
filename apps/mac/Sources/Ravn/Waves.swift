// The sound close by, drawn around the playhead as on Linux (crates/gtk/src/waves.rs), and the slider over all of it.
import AppKit
import QuartzCore
import SwiftUI

/// How high the sound stands, fifty times a second, as the core has worked it out: from 0 to 31.
struct Waves {
    private var steps: [UInt8] = []
    var isEmpty: Bool { steps.isEmpty }

    /// Take in a piece.  It takes the place of what was there from its first letter on.
    mutating func add(_ from: Int, _ heights: String) {
        let from = max(0, from)
        if from < steps.count { steps.removeSubrange(from...) }
        if from > steps.count { steps.append(contentsOf: [UInt8](repeating: 0, count: from - steps.count)) }
        for letter in heights.utf8 { steps.append(letter > 48 ? min(letter - 48, 31) : 0) }
    }
    /// How high the wave is between two times in seconds, from 0 to 1.
    func height(_ from: Double, _ to: Double) -> CGFloat {
        guard to > 0, !steps.isEmpty else { return 0 }
        let a = Int(max(0, from) * 50)
        guard a < steps.count else { return 0 }
        let z = min(max(Int(to * 50), a + 1), steps.count)
        var highest = 0, sum = 0
        for i in a..<z { let step = Int(steps[i]); sum += step; highest = max(highest, step) }
        // Over many seconds the loudest point says nothing, as it is as loud everywhere: how loud it is on the whole does.
        if z - a > 50 { return min(1, CGFloat(sum) / CGFloat(z - a) / 31 * 1.6) }
        return CGFloat(highest) / 31
    }
}

/// Some seconds of the sound: the playhead stands still in the middle and the sound goes by under it.
/// It is the session's, which tells it when to draw.
final class Strip: NSView {
    private weak var session: Session?
    /// A bar, and it with the space after it.
    private static let bar: CGFloat = 2, step: CGFloat = 3
    /// How many seconds are seen.
    private var span = 20.0
    /// Where the user has pulled the sound to, for as long as they hold it.
    private var pulled: Double?
    private var began: (x: CGFloat, time: Double) = (0, 0)
    private var link: CADisplayLink?

    init(session: Session) {
        self.session = session
        super.init(frame: .zero)
        clipsToBounds = true
    }
    required init?(coder: NSCoder) { fatalError("made in code only") }

    /// Draw with the screen while something plays.
    func run(_ on: Bool) {
        if on, link == nil {
            let new = displayLink(target: self, selector: #selector(next(_:)))
            // The sound goes by at some points a second: more pictures than this cost an old machine a lot and show nothing.
            new.preferredFrameRateRange = CAFrameRateRange(minimum: 15, maximum: 30, preferred: 30)
            new.add(to: .main, forMode: .common)
            link = new
        } else if !on { link?.invalidate(); link = nil }
        needsDisplay = true
    }
    @objc private func next(_ link: CADisplayLink) { needsDisplay = true }

    override func draw(_ dirtyRect: NSRect) {
        guard let session, bounds.width > 0, let context = NSGraphicsContext.current?.cgContext else { return }
        let now = pulled ?? session.player.now, wide = bounds.width
        let each = span / Double(wide) * Double(Strip.step)
        // Whole pixels, the same for every bar: then they stay as sharp as they are and as far apart.
        let scale = window?.backingScaleFactor ?? 2
        let start = ((wide / 2 - CGFloat(now / each) * Strip.step) * scale).rounded() / scale
        // Each bar is a stretch of the recording that is the same wherever it is drawn, or they would flicker as they pass.
        let first = max(0, Int((now - span / 2) / each)), last = Int(min(now + span / 2, session.length) / each)
        var quiet: [CGRect] = [], said: [CGRect] = []
        if first <= last {
            for i in first...last {
                let from = Double(i) * each, to = from + each
                // Never lower than 2, so that silence is a line and not a hole.
                let high = max(2, session.waves.height(from, to) * bounds.height)
                let one = CGRect(x: start + CGFloat(i) * Strip.step, y: (bounds.height - high) / 2, width: Strip.bar, height: high)
                if pulled == nil, let word = session.word, from < word.to, to > word.from { said.append(one) } else { quiet.append(one) }
            }
        }
        context.setFillColor(Theme.nsQuiet.cgColor)
        context.fill(quiet)
        context.setFillColor(Theme.nsAccent.cgColor)
        context.fill(said)
        context.setFillColor(Theme.nsInk.cgColor)
        context.fill([CGRect(x: wide / 2 - 0.5, y: 0, width: 1.5, height: bounds.height)])
    }

    // Click to go there, or take hold of the sound and pull.
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    override func resetCursorRects() { addCursorRect(bounds, cursor: .pointingHand) }
    private func across(_ event: NSEvent) -> CGFloat { convert(event.locationInWindow, from: nil).x }
    /// So far from where the playhead was when the button went down.
    private func time(_ by: CGFloat) -> Double { min(max(began.time + Double(by) * span / Double(max(bounds.width, 1)), 0), session?.length ?? 0) }
    override func mouseDown(with event: NSEvent) { began = (across(event), session?.player.now ?? 0) }
    override func mouseDragged(with event: NSEvent) {
        let by = across(event) - began.x
        guard pulled != nil || abs(by) > 4 else { return }
        NSCursor.closedHand.set()
        pulled = time(-by)
        needsDisplay = true
    }
    override func mouseUp(with event: NSEvent) {
        let to = pulled ?? time(began.x - bounds.width / 2)
        pulled = nil
        NSCursor.pointingHand.set()
        session?.go(to: to)
    }
    override func scrollWheel(with event: NSEvent) {
        // A trackpad counts in points, a wheel in notches.
        zoom(pow(1.15, -Double(event.scrollingDeltaY) * (event.hasPreciseScrollingDeltas ? 0.1 : 1)))
    }
    override func magnify(with event: NSEvent) { zoom(1 / max(0.2, 1 + Double(event.magnification))) }
    private func zoom(_ by: Double) {
        span = min(max(span * by, 4), 120)
        needsDisplay = true
    }
}

/// The whole recording: a slider that is a thin line, with a handle when it is pointed at or has the focus.
final class Whole: NSView {
    private weak var session: Session?
    /// The line, and the handle, which is also how high the view is.
    static let line: CGFloat = 3, handle: CGFloat = 12
    private var pointedAt = false { didSet { needsDisplay = true } }
    private var drawn: CGFloat = -1

    init(session: Session) { self.session = session; super.init(frame: .zero) }
    required init?(coder: NSCoder) { fatalError("made in code only") }

    private var played: CGFloat {
        guard let session else { return 0 }
        return CGFloat(min(session.player.now / max(session.length, 0.1), 1)) * bounds.width
    }
    /// The sound has gone on: draw if it can be seen.
    func moved() { if abs(played - drawn) >= 0.5 { needsDisplay = true } }

    override func draw(_ dirtyRect: NSRect) {
        let x = played, y = (bounds.height - Whole.line) / 2, focused = window?.firstResponder === self
        drawn = x
        Theme.nsQuiet.setFill()
        NSBezierPath(rect: NSRect(x: x, y: y, width: bounds.width - x, height: Whole.line)).fill()
        Theme.nsAccent.setFill()
        NSBezierPath(rect: NSRect(x: 0, y: y, width: x, height: Whole.line)).fill()
        guard pointedAt || focused else { return }
        let size = Whole.handle, middle = min(max(x, size / 2), bounds.width - size / 2)
        let round = NSRect(x: middle - size / 2, y: (bounds.height - size) / 2, width: size, height: size)
        NSBezierPath(ovalIn: round).fill()
        if focused {
            // The ring: 2 wide, with the ground between it and the handle.
            Theme.nsGround.setStroke()
            let ring = NSBezierPath(ovalIn: round.insetBy(dx: 3, dy: 3))
            ring.lineWidth = 2
            ring.stroke()
        }
    }

    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        for area in trackingAreas { removeTrackingArea(area) }
        addTrackingArea(NSTrackingArea(rect: .zero, options: [.mouseEnteredAndExited, .activeInKeyWindow, .inVisibleRect], owner: self, userInfo: nil))
    }
    override func mouseEntered(with event: NSEvent) { pointedAt = true }
    override func mouseExited(with event: NSEvent) { pointedAt = false }
    override func resetCursorRects() { addCursorRect(bounds, cursor: .pointingHand) }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    private func go(_ event: NSEvent) {
        guard let session, bounds.width > 0 else { return }
        session.go(to: min(max(Double(convert(event.locationInWindow, from: nil).x / bounds.width), 0), 1) * session.length)
    }
    override func mouseDown(with event: NSEvent) { go(event) }
    override func mouseDragged(with event: NSEvent) { go(event) }

    // The keyboard can come here, but a click leaves it in the text.
    override var acceptsFirstResponder: Bool { NSApp.currentEvent?.type != .leftMouseDown }
    override func becomeFirstResponder() -> Bool { needsDisplay = true; return super.becomeFirstResponder() }
    override func resignFirstResponder() -> Bool { needsDisplay = true; return super.resignFirstResponder() }
    override func keyDown(with event: NSEvent) {
        guard let session else { return super.keyDown(with: event) }
        switch event.keyCode {
        case 123, 125: session.go(to: session.player.now - 5)
        case 124, 126: session.go(to: session.player.now + 5)
        case 121: session.go(to: session.player.now - 60)
        case 116: session.go(to: session.player.now + 60)
        case 115: session.go(to: 0)
        case 119: session.go(to: session.length)
        default: super.keyDown(with: event)
        }
    }
    override func isAccessibilityElement() -> Bool { true }
    override func accessibilityRole() -> NSAccessibility.Role? { .slider }
    override func accessibilityLabel() -> String? { t("Place in the recording") }
    override func accessibilityValue() -> Any? { clock(session?.player.now ?? 0) }
    override func accessibilityPerformIncrement() -> Bool { move(5) }
    override func accessibilityPerformDecrement() -> Bool { move(-5) }
    private func move(_ by: Double) -> Bool {
        guard let session else { return false }
        session.go(to: session.player.now + by)
        return true
    }
}

/// A view the session keeps: the text with its picture, and the two that draw the sound.
struct Drawn: NSViewRepresentable {
    let view: NSView
    func makeNSView(context: Context) -> NSView { view }
    func updateNSView(_ view: NSView, context: Context) {}
}
