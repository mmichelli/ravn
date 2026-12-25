// The picture of the recording beside the text, with the subtitle of what is being said on it.
import AVFoundation
import AppKit
import SwiftUI

/// The picture, as large as there is room for, at the top.  A click plays and stops; the subtitle can be dragged to one of nine places.
final class Film: NSView {
    weak var session: Session?
    let picture = AVPlayerLayer()
    private let caption = Caption()
    /// How wide the picture is for its height.
    var ratio: CGFloat = 16 / 9 { didSet { needsLayout = true } }
    private var subtitle: Subtitle?
    /// Where the button went down, and whether on the subtitle.
    private var held: (at: NSPoint, subtitle: Bool)?
    /// The place the subtitle is being dragged to, as on a keypad.
    private var pulled: Int?
    var isPulled: Bool { pulled != nil }

    init() {
        super.init(frame: .zero)
        wantsLayer = true
        picture.videoGravity = .resizeAspect
        picture.cornerRadius = 12
        picture.masksToBounds = true
        // Under the subtitle.
        picture.zPosition = -1
        layer?.addSublayer(picture)
        caption.isHidden = true
        addSubview(caption)
    }
    required init?(coder: NSCoder) { fatalError("made in code only") }

    private var screen: NSRect {
        let room = NSRect(x: 8, y: 8, width: max(1, bounds.width - 24), height: max(1, bounds.height - 24))
        let wide = min(room.width, room.height * ratio), high = wide / ratio
        return NSRect(x: room.minX + (room.width - wide) / 2, y: room.maxY - high, width: wide, height: high)
    }
    override func layout() {
        super.layout()
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        picture.frame = screen
        CATransaction.commit()
        stand()
    }

    func show(_ new: Subtitle?) {
        if new == subtitle { return }
        subtitle = new
        stand()
    }
    /// Put the subtitle in its place, as large as subtitles usually are for the picture.
    private func stand() {
        caption.isHidden = subtitle == nil
        guard let subtitle else { return }
        let screen = self.screen, spot = pulled ?? subtitle.spot, n = (1...9).contains(spot) ? spot - 1 : 1
        let across = n % 3, up = n / 3
        caption.set(subtitle.lines, size: max(9, screen.height / 18), align: [NSTextAlignment.left, .center, .right][across], widest: max(20, screen.width - 20))
        let size = caption.wanted, room = screen.insetBy(dx: 10, dy: 10)
        caption.frame = NSRect(x: room.minX + max(0, room.width - size.width) * CGFloat(across) / 2, y: room.minY + max(0, room.height - size.height) * CGFloat(up) / 2, width: size.width, height: size.height)
        window?.invalidateCursorRects(for: self)
    }

    override func resetCursorRects() {
        addCursorRect(screen, cursor: .pointingHand)
        if !caption.isHidden { addCursorRect(caption.frame, cursor: .openHand) }
    }
    override func mouseDown(with event: NSEvent) {
        let at = convert(event.locationInWindow, from: nil)
        held = nil
        if screen.contains(at) { held = (at: at, subtitle: !caption.isHidden && caption.frame.contains(at)) }
    }
    override func mouseDragged(with event: NSEvent) {
        guard let held, held.subtitle else { return }
        let at = convert(event.locationInWindow, from: nil), screen = self.screen
        guard pulled != nil || hypot(at.x - held.at.x, at.y - held.at.y) >= 8 else { return }
        NSCursor.closedHand.set()
        let third = { (part: CGFloat) -> Int in min(max(Int(part * 3), 0), 2) }
        let spot = third((at.y - screen.minY) / screen.height) * 3 + third((at.x - screen.minX) / screen.width) + 1
        if spot != pulled { pulled = spot; stand() }
    }
    override func mouseUp(with event: NSEvent) {
        guard held != nil else { return }
        held = nil
        guard let spot = pulled else { session?.playStop(); return }
        pulled = nil
        // It stays where it was let go until the core has it there.
        subtitle?.spot = spot
        stand()
        session?.putSubtitle(spot)
    }
    override func isAccessibilityElement() -> Bool { true }
    override func accessibilityRole() -> NSAccessibility.Role? { .button }
    override func accessibilityLabel() -> String? { t("The video") }
    override func accessibilityPerformPress() -> Bool { session?.playStop(); return true }
}

/// White on black, the usual look of a subtitle.
private final class Caption: NSView {
    private var text = NSAttributedString()
    private(set) var wanted = NSSize.zero

    func set(_ lines: String, size: CGFloat, align: NSTextAlignment, widest: CGFloat) {
        text = Caption.read(lines, size, align)
        let room = text.boundingRect(with: NSSize(width: widest - 12, height: .greatestFiniteMagnitude), options: [.usesLineFragmentOrigin])
        wanted = NSSize(width: min(widest, ceil(room.width) + 12), height: ceil(room.height) + 2)
        needsDisplay = true
    }
    override func draw(_ dirtyRect: NSRect) {
        NSColor.black.withAlphaComponent(0.62).setFill()
        NSBezierPath(roundedRect: bounds, xRadius: 4, yRadius: 4).fill()
        text.draw(with: bounds.insetBy(dx: 6, dy: 1), options: [.usesLineFragmentOrigin])
    }
    /// The film sees to the mouse.
    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    /// The core writes `<b>`, `<i>` and `<u>`, and the signs they are made of as `&lt;`, `&gt;` and `&amp;`.
    private static func read(_ lines: String, _ size: CGFloat, _ align: NSTextAlignment) -> NSAttributedString {
        let out = NSMutableAttributedString(), set = NSMutableParagraphStyle(), usual = NSFont.systemFont(ofSize: size, weight: .medium)
        set.alignment = align
        var rest = Substring(lines), bold = false, italic = false, underline = false, part = ""
        func put() {
            guard !part.isEmpty else { return }
            var look: [NSAttributedString.Key: Any] = [.font: usual.with(bold: bold, italic: italic), .foregroundColor: NSColor.white, .paragraphStyle: set]
            if underline { look[.underlineStyle] = NSUnderlineStyle.single.rawValue }
            out.append(NSAttributedString(string: part, attributes: look))
            part = ""
        }
        while let next = rest.first {
            if let (sign, meant) = [("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")].first(where: { rest.hasPrefix($0.0) }) {
                part += meant
                rest = rest.dropFirst(sign.count)
            } else if let tag = ["<b>", "</b>", "<i>", "</i>", "<u>", "</u>"].first(where: { rest.hasPrefix($0) }) {
                put()
                let on = !tag.hasPrefix("</")
                if tag.contains("b") { bold = on } else if tag.contains("i") { italic = on } else { underline = on }
                rest = rest.dropFirst(tag.count)
            } else {
                part.append(next)
                rest = rest.dropFirst()
            }
        }
        put()
        return out
    }
}

/// The text and the picture: beside each other, or the picture above in a window that is narrower than 900.  The edge between can be dragged.
final class Beside: NSSplitView, NSSplitViewDelegate {
    private let text: NSView, film: NSView
    private var above = false, shows = false
    /// There was room when the edge was last put in its place.
    private var placed = false

    init(text: NSView, film: NSView) {
        self.text = text
        self.film = film
        super.init(frame: .zero)
        isVertical = true
        delegate = self
        addArrangedSubview(text)
    }
    required init?(coder: NSCoder) { fatalError("made in code only") }
    override var dividerThickness: CGFloat { 8 }
    override func drawDivider(in rect: NSRect) {}

    func show(_ on: Bool) { if on != shows { shows = on; arrange() } }
    override func setFrameSize(_ size: NSSize) {
        super.setFrameSize(size)
        let now = size.width < 900
        guard now != above || (shows && !placed) else { return }
        above = now
        // Not while the window is at it.
        DispatchQueue.main.async { [weak self] in self?.arrange() }
    }
    private func arrange() {
        // The text keeps the keyboard, whatever is moved about it.
        let focus = window?.firstResponder
        defer { if let view = focus as? NSView, view.window != nil, window?.firstResponder !== view { window?.makeFirstResponder(view) } }
        if film.superview === self { removeArrangedSubview(film); film.removeFromSuperview() }
        isVertical = !above
        if shows { insertArrangedSubview(film, at: above ? 0 : 1) }
        adjustSubviews()
        let all = above ? bounds.height : bounds.width
        placed = all > 0
        guard shows, placed else { return }
        setPosition(above ? max(166, all * 0.32) : all - max(344, all * 0.38), ofDividerAt: 0)
    }
    /// When the window is another size, the picture keeps its own.
    func splitView(_ splitView: NSSplitView, shouldAdjustSizeOfSubview view: NSView) -> Bool { view !== film }
    func splitView(_ splitView: NSSplitView, constrainMinCoordinate proposedMinimumPosition: CGFloat, ofSubviewAt dividerIndex: Int) -> CGFloat { above ? 166 : 400 }
    func splitView(_ splitView: NSSplitView, constrainMaxCoordinate proposedMaximumPosition: CGFloat, ofSubviewAt dividerIndex: Int) -> CGFloat { above ? bounds.height - 200 : bounds.width - 344 }
}
