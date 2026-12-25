// The page: the text, and beside it, in the same view, a margin with who is speaking and when.
//
// Text Kit 1, with layout only where it is needed: ten hours of transcript open at once.  What is
// not text (the margin, the underlines, the word being said) is drawn for the lines on screen from
// what the core has said, and is never put on the text, so it can neither lag behind nor be typed into.
import AppKit

/// Where each line starts, in UTF-16 units, kept up with every change of the text whoever makes it.
final class Lines: NSObject, NSTextStorageDelegate {
    private(set) var starts = [0]

    func textStorage(_ textStorage: NSTextStorage, didProcessEditing editedMask: NSTextStorageEditActions, range editedRange: NSRange, changeInLength delta: Int) {
        guard editedMask.contains(.editedCharacters) else { return }
        let from = editedRange.location, was = editedRange.length - delta
        var new: [Int] = []
        for (i, unit) in units(textStorage.mutableString, editedRange).enumerated() where unit == 10 { new.append(from + i + 1) }
        // The breaks that stood in what is gone began the lines after them.
        let first = after(from), last = max(first, after(from + was))
        if last > first || !new.isEmpty { starts.replaceSubrange(first..<last, with: new) }
        if delta != 0 { for i in (first + new.count)..<starts.count { starts[i] += delta } }
    }

    /// The first line that starts after a place.
    private func after(_ at: Int) -> Int {
        var low = 0, high = starts.count
        while low < high { let mid = (low + high) / 2; if starts[mid] <= at { low = mid + 1 } else { high = mid } }
        return low
    }
    /// The line a place is in.
    func line(at place: Int) -> Int { max(0, after(place) - 1) }
}

/// The UTF-16 units of a part of a text.
func units(_ text: NSString, _ range: NSRange) -> [unichar] {
    guard range.length > 0 else { return [] }
    var all = [unichar](repeating: 0, count: range.length)
    text.getCharacters(&all, range: range)
    return all
}

final class Page: NSTextView {
    weak var paper: Paper?
    /// The margin, and a column of at most 740 beside it.
    static let margin: CGFloat = 176, right: CGFloat = 28, widest: CGFloat = 944
    static let small = NSFont.monospacedDigitSystemFont(ofSize: 14, weight: .regular)
    static let named = NSFont.systemFont(ofSize: 14, weight: .semibold)
    /// What stands free under the last line, so that it can be read above the bar and what stands on that.
    private static let under: CGFloat = 260, over: CGFloat = 22

    /// How the whole text is set, and the fonts that takes.
    private(set) var dress = Dress()
    private var reading = NSFont.systemFont(ofSize: 17)
    private var bold = NSFont.systemFont(ofSize: 17), italic = NSFont.systemFont(ofSize: 17), both = NSFont.systemFont(ofSize: 17)
    private var spaced = NSParagraphStyle()
    var style: [NSAttributedString.Key: Any] { [.font: reading, .foregroundColor: Theme.nsInk, .paragraphStyle: spaced] }
    private func choose() {
        let size = CGFloat(dress.size), sans = NSFont.systemFont(ofSize: size)
        switch dress.font {
        case "serif": reading = sans.fontDescriptor.withDesign(.serif).flatMap { NSFont(descriptor: $0, size: size) } ?? sans
        case "typewriter": reading = NSFont.monospacedSystemFont(ofSize: size, weight: .regular)
        default: reading = sans
        }
        bold = reading.with(bold: true, italic: false)
        italic = reading.with(bold: false, italic: true)
        both = reading.with(bold: true, italic: true)
        let s = NSMutableParagraphStyle()
        s.lineSpacing = max(0, size * CGFloat(dress.apart) / 100 - NSLayoutManager().defaultLineHeight(for: reading))
        s.paragraphSpacing = 14
        spaced = s
    }
    /// Set the whole text otherwise.  What some letters have of their own is put on again by the paper.
    func set(_ new: Dress) {
        dress = new
        choose()
        typingAttributes = style
        if let storage = textStorage, storage.length > 0 { storage.setAttributes(style, range: NSRange(location: 0, length: storage.length)) }
        needsDisplay = true
    }
    /// Have a line look as the core says.  Only what changes the letters: the marks are drawn.
    func set(_ line: NSRange, _ looks: [Style]) {
        guard let storage = textStorage, line.length > 0, NSMaxRange(line) <= storage.length else { return }
        let looks = looks.filter { Theme.marks[$0.name] == nil && $0.at >= 0 && $0.at + $0.length <= line.length }
        if looks.isEmpty {
            // Most lines have none, and then nothing is laid out again.
            var same = NSRange(), bare = NSRange()
            let font = storage.attribute(.font, at: line.location, longestEffectiveRange: &same, in: line) as? NSFont
            let lined = storage.attribute(.underlineStyle, at: line.location, longestEffectiveRange: &bare, in: line)
            if font == reading, lined == nil, same.length == line.length, bare.length == line.length { return }
        }
        storage.setAttributes(style, range: line)
        let place = { (look: Style) -> NSRange in NSRange(location: line.location + look.at, length: look.length) }
        for look in looks where look.name == "bold" { storage.addAttribute(.font, value: bold, range: place(look)) }
        for look in looks where look.name == "italic" {
            storage.enumerateAttribute(.font, in: place(look), options: []) { font, part, _ in storage.addAttribute(.font, value: (font as? NSFont) == bold ? both : italic, range: part) }
        }
        for look in looks where look.name == "underline" { storage.addAttribute(.underlineStyle, value: NSUnderlineStyle.single.rawValue, range: place(look)) }
    }

    static func make() -> Page {
        let storage = NSTextStorage(), layout = NSLayoutManager()
        let container = NSTextContainer(size: NSSize(width: 0, height: CGFloat.greatestFiniteMagnitude))
        container.widthTracksTextView = true
        layout.allowsNonContiguousLayout = true
        storage.addLayoutManager(layout)
        layout.addTextContainer(container)
        let page = Page(frame: .zero, textContainer: container)
        page.kept = storage
        page.minSize = .zero
        page.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude, height: CGFloat.greatestFiniteMagnitude)
        page.isVerticallyResizable = true
        page.isHorizontallyResizable = false
        page.autoresizingMask = [.width]
        page.isRichText = false
        page.importsGraphics = false
        // Undo is the core's.
        page.allowsUndo = false
        page.usesFontPanel = false
        // What was said is not for the Mac to put right.
        page.isAutomaticQuoteSubstitutionEnabled = false
        page.isAutomaticDashSubstitutionEnabled = false
        page.isAutomaticTextReplacementEnabled = false
        page.isAutomaticSpellingCorrectionEnabled = false
        page.isAutomaticTextCompletionEnabled = false
        page.smartInsertDeleteEnabled = false
        // Asked for by name, as an older Mac or Xcode does not know them: no guesses at the next word, which
        // stand in the text as if they were typed, and no writing tools, which may send the text away.
        for (key, setter, off) in [("inlinePredictionType", "setInlinePredictionType:", 1), ("writingToolsBehavior", "setWritingToolsBehavior:", -1)]
            where page.responds(to: NSSelectorFromString(setter)) { page.setValue(off, forKey: key) }
        page.choose()
        page.wear()
        page.setAccessibilityLabel(t("Transcript"))
        return page
    }
    /// The view does not keep its own text.
    private var kept: NSTextStorage?

    /// Put on the colours, at the start and when others are chosen.
    func wear() {
        backgroundColor = Theme.nsGround
        showSelection()
        showCursor()
        typingAttributes = style
        if let storage = textStorage, storage.length > 0 { storage.addAttribute(.foregroundColor, value: Theme.nsInk, range: NSRange(location: 0, length: storage.length)) }
        needsDisplay = true
    }

    /// What is selected is the match one has gone to.
    var isAtMatch = false { didSet { if isAtMatch != oldValue { showSelection() } } }
    private func showSelection() {
        selectedTextAttributes = [.backgroundColor: isAtMatch ? NSColor.clear : NSColor.selectedTextBackgroundColor]
        needsDisplay = true
    }

    /// The letter the cursor covers, where letters are commands.  At the end of a line there is none, and the usual cursor is there.
    var block: NSRange? { didSet { if block != oldValue { redraw(oldValue); redraw(block); showCursor() } } }
    private var focused = false { didSet { redraw(block) } }
    /// The usual cursor is there all the same, without a colour: hidden in another way it might not be moved by the arrows.
    private func showCursor() { insertionPointColor = block == nil ? Theme.nsAccent : .clear }
    override func becomeFirstResponder() -> Bool {
        guard super.becomeFirstResponder() else { return false }
        focused = true
        return true
    }
    override func resignFirstResponder() -> Bool {
        guard super.resignFirstResponder() else { return false }
        focused = false
        return true
    }
    /// Over the letter, which is written again on it.
    override func draw(_ dirtyRect: NSRect) {
        super.draw(dirtyRect)
        guard focused, let block, let storage = textStorage, sees(block), let box = boxes(block).first else { return }
        Theme.nsAccent.setFill()
        box.fill()
        let letter = NSMutableAttributedString(attributedString: storage.attributedSubstring(from: block))
        letter.addAttribute(.foregroundColor, value: Theme.nsOnFill, range: NSRange(location: 0, length: letter.length))
        // The box begins one size of the font above the line the letters stand on.
        letter.draw(at: NSPoint(x: box.minX, y: box.minY + reading.pointSize - reading.ascender))
    }

    // ---- the column ----

    /// What is left on each side of the column in a wide window.
    private var aside: CGFloat = 0
    private var sizing = false
    override var textContainerOrigin: NSPoint { NSPoint(x: aside + Page.margin, y: Page.over) }
    override func setFrameSize(_ size: NSSize) {
        // The inset is as wide on both sides, so it is half of margin and edge together; the origin above puts the text right.
        if !sizing {
            sizing = true
            let spare = max(0, size.width - Page.widest), inset = (spare + Page.margin + Page.right) / 2
            aside = spare / 2
            if abs(textContainerInset.width - inset) > 0.5 { textContainerInset = NSSize(width: inset, height: (Page.over + Page.under) / 2) }
            sizing = false
        }
        super.setFrameSize(size)
    }

    // ---- drawing ----

    /// What stands in a part of the view.  Only that is laid out for it.
    private func inSight(_ part: NSRect, _ layout: NSLayoutManager, _ container: NSTextContainer) -> NSRange {
        let glyphs = layout.glyphRange(forBoundingRect: NSRect(x: 0, y: part.minY - textContainerOrigin.y, width: container.size.width, height: part.height), in: container)
        return layout.characterRange(forGlyphRange: glyphs, actualGlyphRange: nil)
    }
    /// Draw a place again, if it is in sight.
    func redraw(_ place: NSRange?) {
        guard let place, sees(place) else { return }
        for box in boxes(place) { setNeedsDisplay(box.insetBy(dx: -3, dy: -2)) }
    }

    override func drawBackground(in rect: NSRect) {
        super.drawBackground(in: rect)
        let seen = rect.intersection(bounds)
        guard let paper, let layout = layoutManager, let container = textContainer, !seen.isEmpty else { return }
        let origin = textContainerOrigin, starts = paper.lines.starts, length = paper.storage.length
        let shown = inSight(seen, layout, container)
        let first = paper.lines.line(at: shown.location), last = paper.lines.line(at: NSMaxRange(shown))

        // What the user has marked lies under what is looked for and what is being said.
        for i in first...max(first, last) where i < paper.rows.count && i < starts.count {
            for look in paper.rows[i].looks where starts[i] + look.at + look.length <= length { if let colour = Theme.marks[look.name] { fill(NSRange(location: starts[i] + look.at, length: look.length), colour) } }
        }
        for place in paper.matches[paper.match(after: shown.location)...] {
            if place.location >= NSMaxRange(shown) { break }
            fill(place, isAtMatch && place.location == selectedRange().location ? Theme.matchNow : Theme.match)
        }
        if let said = paper.said, said.location <= NSMaxRange(shown), NSMaxRange(said) >= shown.location { fill(said, Theme.said) }

        for i in first...max(first, last) where i < paper.rows.count && i < starts.count {
            let row = paper.rows[i], start = starts[i], end = i + 1 < starts.count ? starts[i + 1] - 1 : length
            let top: NSRect, foot: CGFloat, bottom: CGFloat
            if start < length {
                let glyph = layout.glyphIndexForCharacter(at: start)
                top = layout.lineFragmentRect(forGlyphAt: glyph, effectiveRange: nil)
                foot = top.minY + layout.location(forGlyphAt: glyph).y
                bottom = layout.lineFragmentRect(forGlyphAt: layout.glyphIndexForCharacter(at: min(end, length - 1)), effectiveRange: nil).maxY
            } else {
                top = layout.extraLineFragmentRect
                foot = top.minY + reading.ascender
                bottom = top.maxY
            }
            // On the line the words stand on.  A time that is not known is empty, and nothing stands there.
            write(row.time, Page.small, Theme.nsMuted, x: aside + 14, foot: origin.y + foot, width: 58)
            if !row.name.isEmpty { write(row.name, Page.named, Theme.person(row.who ?? 0), x: aside + 72, foot: origin.y + foot, width: Page.margin - 82) }
            // A quiet line beside what has been checked.
            if row.checked {
                Theme.nsQuiet.setFill()
                NSRect(x: aside + 3, y: origin.y + top.minY, width: 3, height: bottom - top.minY).fill()
            }
            for d in row.doubts where d.count == 2 && start + d[0] + d[1] <= end { underline(NSRange(location: start + d[0], length: d[1])) }
        }
    }

    private func write(_ text: String, _ font: NSFont, _ colour: NSColor, x: CGFloat, foot: CGFloat, width: CGFloat) {
        if text.isEmpty { return }
        let cut = NSMutableParagraphStyle()
        cut.lineBreakMode = .byTruncatingTail
        (text as NSString).draw(in: NSRect(x: x, y: foot - font.ascender, width: width, height: font.ascender - font.descender + 4), withAttributes: [.font: font, .foregroundColor: colour, .paragraphStyle: cut])
    }

    /// Where some of the text stands in the view: for each line of it on screen, a box as high as the letters.
    private func boxes(_ range: NSRange) -> [NSRect] {
        guard let layout = layoutManager, let length = textStorage?.length, range.length > 0, NSMaxRange(range) <= length else { return [] }
        let origin = textContainerOrigin, glyphs = layout.glyphRange(forCharacterRange: range, actualCharacterRange: nil)
        var found: [NSRect] = []
        layout.enumerateLineFragments(forGlyphRange: glyphs) { rect, _, container, line, _ in
            let part = NSIntersectionRange(line, glyphs)
            guard part.length > 0 else { return }
            let across = layout.boundingRect(forGlyphRange: part, in: container)
            let foot = rect.minY + layout.location(forGlyphAt: part.location).y
            found.append(NSRect(x: origin.x + across.minX, y: origin.y + foot - self.reading.pointSize, width: across.width, height: self.reading.pointSize * 1.3))
        }
        return found
    }
    private func fill(_ range: NSRange, _ colour: NSColor) {
        colour.setFill()
        for box in boxes(range) { NSBezierPath(roundedRect: box.insetBy(dx: -1.5, dy: 0), xRadius: 4, yRadius: 4).fill() }
    }
    private func underline(_ range: NSRange) {
        Theme.doubt.setStroke()
        for box in boxes(range) {
            let wave = NSBezierPath()
            var x = box.minX, up = true
            wave.move(to: NSPoint(x: x, y: box.maxY - 1))
            while x < box.maxX {
                x += 2
                wave.line(to: NSPoint(x: x, y: up ? box.maxY - 3 : box.maxY - 1))
                up.toggle()
            }
            wave.lineWidth = 1.2
            wave.lineJoinStyle = .round
            wave.stroke()
        }
    }

    // ---- showing a place ----

    /// Where a place is, also when nothing stands there.
    func box(at place: NSRange) -> NSRect {
        if let box = boxes(place).first { return box }
        guard let layout = layoutManager, let length = textStorage?.length else { return .zero }
        // After the last letter: on its line, or on the empty line below it.
        var rect = layout.extraLineFragmentRect
        if place.location < length || (length > 0 && layout.extraLineFragmentTextContainer == nil) {
            let glyph = layout.glyphIndexForCharacter(at: min(place.location, length - 1))
            rect = layout.lineFragmentRect(forGlyphAt: glyph, effectiveRange: nil)
        }
        return rect.offsetBy(dx: textContainerOrigin.x, dy: textContainerOrigin.y)
    }

    /// Whether any of a place can be seen.
    func sees(_ place: NSRange) -> Bool {
        guard let layout = layoutManager, let container = textContainer else { return false }
        // From what is in sight, so that a place far away need not be laid out to know that it is not.
        let shown = inSight(visibleRect, layout, container)
        return place.location < NSMaxRange(shown) && NSMaxRange(place) > shown.location
    }

    /// Bring a place to the upper part of the window, unless it can be read where it is.
    func reveal(_ place: NSRange, always: Bool = false) {
        guard let clip = enclosingScrollView?.contentView else { return }
        let there = box(at: place), seen = clip.bounds
        if !always, there.minY > seen.minY + 10, there.maxY < seen.minY + min(seen.height * 0.75, seen.height - covered) { return }
        let to = NSPoint(x: 0, y: max(0, min(there.minY - seen.height / 4, frame.height - seen.height)))
        // At the end of the text there may be nowhere to go.
        if abs(to.y - seen.minY) < 1 { return }
        if Motion.moves, abs(to.y - seen.minY) < seen.height * 2 {
            NSAnimationContext.runAnimationGroup { c in
                c.duration = Motion.change
                clip.animator().setBoundsOrigin(to)
            }
        } else { clip.setBoundsOrigin(to) }
        enclosingScrollView?.reflectScrolledClipView(clip)
    }

    /// How much of the view the bar and the card above it stand over.
    var covered: CGFloat = 110
    /// The line being worked on is never behind the bar.
    func clearOfBar(_ place: Int) {
        guard let clip = enclosingScrollView?.contentView else { return }
        let line = box(at: NSRange(location: place, length: 0)), seen = clip.bounds, hidden = line.maxY - (seen.maxY - covered)
        guard hidden > 0, line.minY < seen.maxY + 40 else { return }
        clip.setBoundsOrigin(NSPoint(x: seen.minX, y: max(0, min(seen.minY + hidden, frame.height - seen.height))))
        enclosingScrollView?.reflectScrolledClipView(clip)
    }

    /// Bring a place into sight, and no further than that.
    func keepInSight(_ place: Int) {
        scrollRangeToVisible(NSRange(location: place, length: 0))
        clearOfBar(place)
    }
    /// Have a place in the middle of what is in sight.
    func center(_ place: Int) {
        guard let clip = enclosingScrollView?.contentView else { return }
        let line = box(at: NSRange(location: place, length: 0)), seen = clip.bounds
        clip.setBoundsOrigin(NSPoint(x: seen.minX, y: max(0, min(line.midY - (seen.height - covered) / 2, frame.height - seen.height))))
        enclosingScrollView?.reflectScrolledClipView(clip)
    }

    // ---- by the rows on the screen ----

    /// How far across one was when going up or down began, for as long as nothing else has moved the cursor.
    private var column: (x: CGFloat, at: Int)?

    private func breaks(_ place: Int) -> Bool { textStorage?.mutableString.character(at: place) == 10 }
    /// The row a place is on: its letters, with the break that ends it, and its box in the column.
    private func row(of place: Int) -> (letters: NSRange, box: NSRect) {
        guard let layout = layoutManager, let length = textStorage?.length else { return (NSRange(), .zero) }
        // The empty row after a last break has no letters.
        if place >= length, length == 0 || breaks(length - 1) { return (NSRange(location: length, length: 0), layout.extraLineFragmentRect) }
        var glyphs = NSRange()
        let box = layout.lineFragmentRect(forGlyphAt: layout.glyphIndexForCharacter(at: min(place, length - 1)), effectiveRange: &glyphs)
        return (layout.characterRange(forGlyphRange: glyphs, actualGlyphRange: nil), box)
    }
    private func across(_ place: Int) -> CGFloat {
        guard let layout = layoutManager, let container = textContainer, let length = textStorage?.length else { return 0 }
        if place < length { return row(of: place).box.minX + layout.location(forGlyphAt: layout.glyphIndexForCharacter(at: place)).x }
        if length == 0 || breaks(length - 1) { return container.lineFragmentPadding }
        return layout.boundingRect(forGlyphRange: NSRange(location: layout.glyphIndexForCharacter(at: length - 1), length: 1), in: container).maxX
    }
    /// So many rows down from a place, or up.  `letters`: on a letter, and not after the last one.  Past the first row and the last is
    /// the start of the text and the end of it; with `stays` one goes no further than there are rows.
    func rows(_ n: Int, from place: Int, letters: Bool, stays: Bool) -> Int {
        guard let length = textStorage?.length else { return place }
        let x: CGFloat
        if let was = column, was.at == place { x = was.x } else { x = across(place) }
        var on = row(of: place), left = abs(n)
        while left > 0 {
            let next = n > 0 ? NSMaxRange(on.letters) : on.letters.location - 1
            if next < 0 || (n > 0 && (on.letters.length == 0 || (next == length && !breaks(length - 1)))) { break }
            on = row(of: next)
            left -= 1
        }
        if left > 0, !stays { column = nil; return n < 0 ? 0 : length }
        if left == abs(n) { return place }
        let to = nearest(x, on.letters, on.box, letters)
        column = (x: x, at: to)
        return to
    }
    private func nearest(_ x: CGFloat, _ row: NSRange, _ box: NSRect, _ letters: Bool) -> Int {
        guard let layout = layoutManager, let container = textContainer, let text = textStorage?.mutableString, row.length > 0 else { return row.location }
        let last = NSMaxRange(row) - 1
        var end = breaks(last) ? last : NSMaxRange(row)
        // After the last letter of a row that goes on is the next row.
        if end > row.location, letters || (!breaks(last) && end < text.length) { end = text.rangeOfComposedCharacterSequence(at: end - 1).location }
        var part: CGFloat = 0
        var at = layout.characterIndex(for: NSPoint(x: x, y: box.midY), in: container, fractionOfDistanceBetweenInsertionPoints: &part)
        if part > 0.5, at < text.length { at = NSMaxRange(text.rangeOfComposedCharacterSequence(at: at)) }
        return min(max(at, row.location), end)
    }
    /// How many rows half of what is in sight is.
    func half(at place: Int) -> Int { max(1, Int((visibleRect.height - covered) / max(row(of: place).box.height, 1) / 2)) }

    // ---- typing ----

    /// How deep we are in the text view's own handling of what was typed.
    private var inside = 0
    private func within(_ handle: () -> Void) {
        inside += 1
        handle()
        inside -= 1
        if inside == 0 { paper?.composed() }
    }
    override func setMarkedText(_ string: Any, selectedRange: NSRange, replacementRange: NSRange) {
        letGo(replacementRange)
        paper?.composes(replacementRange)
        within { super.setMarkedText(string, selectedRange: selectedRange, replacementRange: replacementRange) }
    }
    override func insertText(_ string: Any, replacementRange: NSRange) {
        letGo(replacementRange)
        within { super.insertText(string, replacementRange: replacementRange) }
    }
    /// With Emacs' mark set, and where letters are commands, what is written takes the place of nothing.  The core sees to keys; this is for what else writes.
    private func letGo(_ place: NSRange) {
        guard let paper, let session = paper.session, session.marked || session.block, place.location == NSNotFound, !hasMarkedText() else { return }
        paper.select(from: paper.head, to: paper.head)
    }
    override func unmarkText() { within { super.unmarkText() } }

    /// What is copied here is not what the core remembers as deleted.  It is told before a cut takes anything out.
    private func tellCopied() { if selectedRange().length > 0 { paper?.session?.ask("copied", quiet: true) } }
    override func copy(_ sender: Any?) {
        tellCopied()
        super.copy(sender)
    }
    override func cut(_ sender: Any?) {
        tellCopied()
        super.cut(sender)
    }
    /// One change, in the place of what is selected.
    override func paste(_ sender: Any?) {
        guard isEditable, let text = NSPasteboard.general.string(forType: .string), !text.isEmpty else { return }
        paper?.calm { [weak self] in
            guard let self else { return }
            self.insertText(text, replacementRange: self.selectedRange())
        }
    }
    override func pasteAsPlainText(_ sender: Any?) { paste(sender) }

    override func keyDown(with event: NSEvent) {
        guard let paper else { return super.keyDown(with: event) }
        // Pressed while an answer is on its way: in its turn.
        if paper.waits { paper.calm { [weak self] in self?.keyDown(with: event) }; return }
        // Tab plays and stops.
        if event.keyCode == 48, event.modifierFlags.intersection([.command, .option, .control, .shift]).isEmpty, !hasMarkedText() { paper.session?.playStop(); return }
        paper.session?.stopFollowing()
        // To the ends of the row, as elsewhere than on a Mac; a Mac would only scroll.
        if event.keyCode == 115 || event.keyCode == 119, event.modifierFlags.intersection([.command, .option, .control]).isEmpty, !hasMarkedText() {
            switch (event.keyCode == 115, event.modifierFlags.contains(.shift)) {
            case (true, false): moveToLeftEndOfLine(nil)
            case (true, true): moveToLeftEndOfLineAndModifySelection(nil)
            case (false, false): moveToRightEndOfLine(nil)
            case (false, true): moveToRightEndOfLineAndModifySelection(nil)
            }
        } else { super.keyDown(with: event) }
        paper.clearOfBar()
    }
    // At the edges of the text there is nothing to delete, and nothing to beep about.
    private var atStart: Bool { selectedRange() == NSRange(location: 0, length: 0) }
    private var atEnd: Bool { selectedRange() == NSRange(location: textStorage?.length ?? 0, length: 0) }
    override func deleteBackward(_ sender: Any?) { if !atStart { super.deleteBackward(sender) } }
    override func deleteWordBackward(_ sender: Any?) { if !atStart { super.deleteWordBackward(sender) } }
    override func deleteToBeginningOfLine(_ sender: Any?) { if !atStart { super.deleteToBeginningOfLine(sender) } }
    override func deleteToEndOfParagraph(_ sender: Any?) { if !atEnd { super.deleteToEndOfParagraph(sender) } }
    override func deleteForward(_ sender: Any?) { if !atEnd { super.deleteForward(sender) } }
    override func deleteWordForward(_ sender: Any?) { if !atEnd { super.deleteWordForward(sender) } }
    /// Escape would offer to finish the word.
    override func complete(_ sender: Any?) { paper?.session?.escape() }
    override func cancelOperation(_ sender: Any?) { paper?.session?.escape() }

    // ---- the mouse ----

    private func besideText(_ event: NSEvent) -> NSPoint? {
        let p = convert(event.locationInWindow, from: nil)
        return p.x < textContainerOrigin.x ? p : nil
    }
    /// The character under a point of the view.
    private func character(at p: NSPoint) -> Int {
        guard let layout = layoutManager, let container = textContainer else { return 0 }
        return layout.characterIndex(for: NSPoint(x: p.x - textContainerOrigin.x, y: p.y - textContainerOrigin.y), in: container, fractionOfDistanceBetweenInsertionPoints: nil)
    }
    override func mouseDown(with event: NSEvent) {
        guard let paper, let session = paper.session else { return super.mouseDown(with: event) }
        if let p = besideText(event) {
            if p.x >= aside { session.who(at: character(at: NSPoint(x: textContainerOrigin.x + 1, y: p.y)), beside: p) }
            return
        }
        session.stopFollowing()
        guard event.modifierFlags.contains(.command) else {
            super.mouseDown(with: event)
            session.rest()
            // It has been let go by now.  A click that selects nothing goes there in the recording.
            let up = window?.mouseLocationOutsideOfEventStream ?? event.locationInWindow
            if event.clickCount == 1, !event.modifierFlags.contains(.shift), selectedRange().length == 0, hypot(up.x - event.locationInWindow.x, up.y - event.locationInWindow.y) < 5 { session.goSentence() }
            return
        }
        let at = character(at: convert(event.locationInWindow, from: nil))
        paper.calm { [weak self] in
            self?.setSelectedRange(NSRange(location: min(at, paper.storage.length), length: 0))
            session.playHere()
        }
    }
    /// The buttons on the side of a mouse.
    override func otherMouseDown(with event: NSEvent) {
        switch event.buttonNumber {
        case 3: paper?.session?.run("place-back")
        case 4: paper?.session?.run("place-on")
        default: super.otherMouseDown(with: event)
        }
    }
    /// Three clicks take the turn, without the break after it.
    override func selectionRange(forProposedRange proposedCharRange: NSRange, granularity: NSSelectionGranularity) -> NSRange {
        var all = super.selectionRange(forProposedRange: proposedCharRange, granularity: granularity)
        if granularity == .selectByParagraph, all.length > 0, let text = textStorage?.mutableString, NSMaxRange(all) <= text.length, text.character(at: NSMaxRange(all) - 1) == 10 { all.length -= 1 }
        return all
    }
    override func mouseMoved(with event: NSEvent) {
        // Over the bar the text's own cursor is of no use.
        if let top = window?.contentView?.hitTest(event.locationInWindow), !top.isDescendant(of: self) { NSCursor.arrow.set(); return }
        if besideText(event) == nil { super.mouseMoved(with: event) } else { NSCursor.pointingHand.set() }
    }
    override func menu(for event: NSEvent) -> NSMenu? {
        paper?.session?.stopFollowing()
        let menu = super.menu(for: event) ?? NSMenu()
        let who = NSMenuItem(title: t("Speaker"), action: #selector(Session.whoHere(_:)), keyEquivalent: "")
        let ours = [Commands.item("play-here"), Commands.item("quote"), who, NSMenuItem.separator()]
        for (i, item) in ours.enumerated() {
            item.target = paper?.session
            menu.insertItem(item, at: i)
        }
        return menu
    }
    /// A file dropped on the text is opened, not written into it.
    override func performDragOperation(_ sender: NSDraggingInfo) -> Bool {
        let files = sender.draggingPasteboard.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL] ?? []
        guard !files.isEmpty else { return super.performDragOperation(sender) }
        for file in files { Delegate.shared.open(file.path) }
        return true
    }
}
