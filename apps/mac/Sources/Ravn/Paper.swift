// The text on screen and the text in the core, kept the same while somebody types.
//
// The core has the transcript.  What is typed must be on screen at once, and the core's answer comes a
// moment later, so:
//
// 1. A change within one line is known beforehand: the core does to it just what the text view does.
//    It goes on screen at once and to the core at the same time.  Its answer is only checked.
// 2. What makes or takes away a line break is not: the core also sees to the spaces where lines meet.
//    Neither are undo, redo and replacing.  Those are asked for, and nothing is done to the text
//    before the answer: keys pressed meanwhile (it is a few thousandths of a second) wait, and are
//    then handled as if they had been pressed after it.
// 3. The core answers in order, but what the engine hears can come in between.  A place the core
//    names is a place in its text as it was then.  What has been typed since is known (`sent`, what is
//    not yet answered), so the place is moved past it (`now`).  The core does the same from its side, as
//    the engine only ever adds at the end.
// 4. Should an answer ever differ from what was put on screen, the screen gives way: what is not
//    answered is taken back, the core's change made, and the rest put on again (`rebase`).
// 5. While an input method or a dead key is composing, the text has letters in it that may never be.
//    Nothing is sent before they are settled; then what has changed since it began is one change.
import AppKit

@MainActor final class Paper: NSObject, NSTextViewDelegate {
    /// On screen already, and not answered.
    private struct Edit {
        let id: Int; let at: Int; let text: String; let was: String
        var removed: Int { was.utf16.count }
        var added: Int { text.utf16.count }
    }
    weak var session: Session?
    let page: Page, scroll = NSScrollView(), storage: NSTextStorage, lines = Lines()
    private(set) var rows: [Row] = []
    /// The word being said, and what is looked for.
    var said: NSRange? { didSet { if said != oldValue { page.needsDisplay = true } } }
    var matches: [NSRange] = [] { didSet { page.needsDisplay = true; showMatch() } }

    private var sent: [Edit] = []
    /// The request that is waited for, and what is to be done after it.
    private var awaited: Int?
    private var later: [() -> Void] = []
    var waits: Bool { awaited != nil }
    /// The text as it was when composing began, and where that was.
    private var before: (text: NSMutableString, at: Int)?
    /// The text is being changed by us, not by the user.
    private var putting = false

    override init() {
        let made = Page.make()
        page = made
        storage = made.textStorage ?? NSTextStorage()
        super.init()
        storage.delegate = lines
        page.paper = self
        page.delegate = self
        scroll.documentView = page
        scroll.hasVerticalScroller = true
        scroll.autohidesScrollers = true
        scroll.drawsBackground = true
        scroll.backgroundColor = Theme.nsGround
        // Only what the user scrolls is told of here.
        for name in [NSScrollView.willStartLiveScrollNotification, NSScrollView.didLiveScrollNotification] {
            NotificationCenter.default.addObserver(self, selector: #selector(scrolled(_:)), name: name, object: scroll)
        }
    }
    @objc private func scrolled(_ note: Notification) { session?.stopFollowing() }

    func wear() { page.wear(); scroll.backgroundColor = Theme.nsGround }
    var cursor: NSRange { page.selectedRange() }
    /// The first and the last place of the selection, for the core.
    var span: [String: Any] { ["from": cursor.location, "to": NSMaxRange(cursor)] }
    func select(_ at: Int, _ length: Int) {
        let from = min(max(at, 0), storage.length)
        let place = NSRange(location: from, length: min(max(length, 0), storage.length - from))
        page.setSelectedRange(place)
        page.reveal(place)
    }

    // ---- from the user ----

    func textView(_ textView: NSTextView, shouldChangeTextInRanges affectedRanges: [NSValue], replacementStrings: [String]?) -> Bool {
        // Without strings it is only about how the text looks.
        guard !putting, before == nil, let texts = replacementStrings, texts.count == affectedRanges.count else { return true }
        let ranges = affectedRanges.map { $0.rangeValue }
        if ranges.count == 1, !waits, within(ranges[0], texts[0]) {
            if ranges[0].length > 0 || !texts[0].isEmpty { tell(ranges[0], texts[0]) }
            return true
        }
        // From the last to the first, so that none moves another.
        for i in ranges.indices.sorted(by: { ranges[$0].location > ranges[$1].location }) {
            calm { [weak self] in self?.request(ranges[i], texts[i]) }
        }
        return false
    }

    func textViewDidChangeSelection(_ notification: Notification) {
        showMatch()
        if !putting { session?.moved() }
    }
    /// The match one has gone to has a colour of its own, which the selection's would hide.
    private func showMatch() { page.isAtMatch = !matches.isEmpty && matches.contains(cursor) }

    /// A change that neither makes nor takes away a line.
    private func within(_ range: NSRange, _ text: String) -> Bool { !breaks(text) && lines.line(at: range.location) == lines.line(at: NSMaxRange(range)) }
    private func breaks(_ text: String) -> Bool { text.unicodeScalars.contains { $0 == "\n" || $0 == "\r" || $0 == "\u{2028}" || $0 == "\u{2029}" } }

    /// This is on screen, or about to be: the core does it too.
    private func tell(_ range: NSRange, _ text: String, was: String? = nil) {
        let was = was ?? storage.mutableString.substring(with: range)
        guard let id = session?.ask("edit", ["at": range.location, "removed": range.length, "text": text]) else { return }
        sent.append(Edit(id: id, at: range.location, text: text, was: was))
        // The underlines of the line go along until the answer has them; that of a word that is changed goes.
        let i = lines.line(at: range.location), at = range.location - lines.starts[i], by = text.utf16.count - range.length
        if rows.indices.contains(i) {
            rows[i].doubts = rows[i].doubts.compactMap { (d: [Int]) -> [Int]? in
                guard d.count == 2 else { return nil }
                if d[0] + d[1] < at { return d }
                return d[0] > at + range.length ? [d[0] + by, d[1]] : nil
            }
        }
        slide(range.location, range.length, text.utf16.count)
        session?.stopFollowing()
    }
    /// The marks go along with the words they are on.
    private func slide(_ at: Int, _ removed: Int, _ added: Int) {
        let moved = { (r: NSRange) -> NSRange? in
            if NSMaxRange(r) <= at { return r }
            return r.location >= at + removed ? NSRange(location: r.location + added - removed, length: r.length) : nil
        }
        said = said.flatMap(moved)
        if !matches.isEmpty { matches = matches.compactMap(moved) }
    }
    /// The core is to do this, and we what it answers.
    private func request(_ range: NSRange, _ text: String) {
        let from = min(range.location, storage.length)
        change("edit", ["at": from, "removed": min(range.length, storage.length - from), "text": text])
        session?.stopFollowing()
    }

    /// Ask for something that changes the text.  Only when it is `calm`.
    func change(_ cmd: String, _ args: [String: Any] = [:], then: ((Reply) -> Void)? = nil) { awaited = session?.ask(cmd, args, then: then) }

    /// Do this now, or when the answer that is waited for is on screen.  What is being composed is settled first.
    func calm(_ what: @escaping () -> Void) {
        if waits { later.append(what); return }
        if page.hasMarkedText() { page.inputContext?.discardMarkedText(); page.unmarkText() }
        // What was settled may itself have to be waited for.
        if waits { later.append(what); return }
        what()
    }
    private func go() {
        awaited = nil
        var next = later
        later = []
        while !next.isEmpty {
            next.removeFirst()()
            if waits { later = next + later; return }
        }
    }

    // ---- composing ----

    func composes(at place: Int) {
        guard before == nil else { return }
        before = (NSMutableString(string: storage.string), min(place, storage.length))
    }
    /// The text view has handled something: if that was the end of composing, what it came to is one change.
    func composed() {
        guard let was = before, !page.hasMarkedText() else { return }
        before = nil
        let (range, text) = difference(was.text, storage.mutableString)
        if range.length == 0 && text.isEmpty { return }
        let gone = was.text.substring(with: range)
        if !waits, !breaks(text), !breaks(gone) { tell(range, text, was: gone); return }
        // The core sees to line breaks: back to what it has, and ask.
        put(range.location, text.utf16.count, gone)
        calm { [weak self] in self?.request(range, text) }
    }

    /// The smallest change that makes one text of another.
    private func difference(_ old: NSString, _ new: NSString) -> (NSRange, String) {
        let a = units(old, NSRange(location: 0, length: old.length)), b = units(new, NSRange(location: 0, length: new.length))
        let least = min(a.count, b.count)
        var head = 0, tail = 0
        while head < least, a[head] == b[head] { head += 1 }
        // Never in the middle of a character that is two units.
        if head > 0, UTF16.isLeadSurrogate(a[head - 1]) { head -= 1 }
        while tail < least - head, a[a.count - 1 - tail] == b[b.count - 1 - tail] { tail += 1 }
        if tail > 0, UTF16.isTrailSurrogate(a[a.count - tail]) { tail -= 1 }
        return (NSRange(location: head, length: a.count - head - tail), new.substring(with: NSRange(location: head, length: b.count - head - tail)))
    }

    // ---- from the core ----

    /// A place the core named, where it is now on screen.
    func now(_ place: Int) -> Int {
        let at = past(place)
        guard let was = before, was.at <= at else { return at }
        return max(was.at, at + storage.length - was.text.length)
    }
    private func past(_ place: Int) -> Int {
        var at = place
        for e in sent where at >= e.at { at = at >= e.at + e.removed ? at + e.added - e.removed : e.at + e.added }
        return at
    }
    func now(_ place: [Int]) -> NSRange? {
        guard place.count == 2 else { return nil }
        let a = now(place[0]), z = now(place[0] + place[1])
        return z > a && z <= storage.length ? NSRange(location: a, length: z - a) : nil
    }

    /// A transcript has been opened.
    func fill(_ text: String) {
        putting = true
        rows = []
        storage.setAttributedString(NSAttributedString(string: text, attributes: Page.style))
        page.typingAttributes = Page.style
        putting = false
    }

    func take(_ r: Reply) {
        if let edit = sent.first, edit.id == r.id {
            sent.removeFirst()
            if !agrees(edit, r.change) { rebase(edit, r.change) }
        } else if let c = r.change {
            // Where on screen first: what it is reckoned from is changed next.
            let at = past(c.at), here = now(c.at)
            // What is being composed is compared with the text as it was, which gets this too.
            if let was = before, at >= was.at, at + c.removed <= was.text.length { was.text.replaceCharacters(in: NSRange(location: at, length: c.removed), with: c.text) }
            put(here, c.removed, c.text)
            if let cursor = c.cursor, before == nil { page.setSelectedRange(NSRange(location: min(cursor, storage.length), length: 0)); page.scrollRangeToVisible(page.selectedRange()) }
        }
        if let r = r.rows, r.from + r.removed <= rows.count { rows.replaceSubrange(r.from..<(r.from + r.removed), with: r.rows); page.needsDisplay = true }
        if let id = r.id, id == awaited { go() }
    }

    private func agrees(_ edit: Edit, _ change: Change?) -> Bool {
        guard let c = change else { return edit.text == edit.was }
        guard c.text.utf16.count - c.removed == edit.added - edit.removed else { return false }
        // With more on its way only the length can be compared; the last answer has the text compared.
        guard sent.isEmpty, before == nil else { return true }
        let place = NSRange(location: c.at, length: c.text.utf16.count)
        return NSMaxRange(place) <= storage.length && storage.mutableString.substring(with: place) == c.text
    }
    private func rebase(_ edit: Edit, _ change: Change?) {
        if before != nil { page.inputContext?.discardMarkedText(); page.unmarkText() }
        let since = sent
        for e in since.reversed() { put(e.at, e.added, e.was) }
        put(edit.at, edit.added, edit.was)
        if let c = change { put(c.at, c.removed, c.text) }
        for e in since { put(e.at, e.removed, e.text) }
    }

    /// Change what is on screen.  The cursor stays by its words, and the view where it is.
    private func put(_ at: Int, _ removed: Int, _ text: String) {
        let added = text.utf16.count
        guard removed > 0 || added > 0, at >= 0, removed >= 0, at + removed <= storage.length else { return }
        putting = true
        let cursor = page.selectedRange()
        storage.replaceCharacters(in: NSRange(location: at, length: removed), with: NSAttributedString(string: text, attributes: Page.style))
        if !page.hasMarkedText() {
            let moved = { (p: Int) -> Int in
                if p <= at { return p }
                return p >= at + removed ? p + added - removed : at + added
            }
            let a = moved(cursor.location), z = moved(NSMaxRange(cursor))
            page.setSelectedRange(NSRange(location: a, length: max(0, z - a)))
        }
        slide(at, removed, added)
        putting = false
    }

    /// The core is gone: nothing more can be saved, so nothing more is typed.
    func stop() {
        page.isEditable = false
        awaited = nil
        sent = []
        // Closing the window may be among what waits.
        let left = later
        later = []
        for what in left { what() }
    }
}
