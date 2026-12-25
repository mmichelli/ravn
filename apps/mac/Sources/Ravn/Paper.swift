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
//    What the core says meanwhile waits too (`held`): text put in beside the letters could become part
//    of them, and be taken away with them.
// 6. A change the user did not make leaves both ends of the selection at the same letters.  What is put
//    in at either end is not selected, or the next key would take it away.
//
// Ten hours are 126,000 words in 7,000 turns: nothing here goes through the text for a key, only once
// each through where the lines start and where the matches are, which move with it.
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
    var said: NSRange? { didSet { if said != oldValue { page.redraw(oldValue); page.redraw(said) } } }
    /// In the order they stand in, and none over another.
    var matches: [NSRange] = [] { didSet { page.needsDisplay = true; showMatch() } }

    private var sent: [Edit] = []
    /// The request that is waited for, and what is to be done after it.
    private var awaited: Int?
    private var later: [() -> Void] = []
    var waits: Bool { awaited != nil }
    /// The lines composing began in as they were, where they start, and how long the whole text was.
    private var before: (text: String, at: Int, length: Int)?
    /// What the core has said since then.
    private var held: [Reply] = []
    /// Lines that have to be made to look as the core says, once nothing typed is on its way: places are not the same before that.
    private var bare: Range<Int>?
    /// The selection as it was, and the end of it that moves.
    private var chosen = NSRange()
    private(set) var head = 0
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
    /// Set the whole text otherwise.
    func set(_ dress: Dress) {
        guard dress != page.dress else { return }
        page.set(dress)
        strip(0..<rows.count)
        clothe()
    }
    var cursor: NSRange { page.selectedRange() }
    /// The first and the last place of the selection, for the core.
    var span: [String: Any] { ["from": cursor.location, "to": NSMaxRange(cursor)] }
    /// The end of the selection that stays and the one that moves, for the keys.
    var ends: [String: Any] { ["from": cursor.location + (head == cursor.location ? cursor.length : 0), "to": head] }
    /// As the core has it: from here, with the cursor there.
    func select(from: Int, to: Int) {
        let from = min(max(from, 0), storage.length), to = min(max(to, 0), storage.length)
        page.setSelectedRange(NSRange(location: min(from, to), length: abs(to - from)))
        (chosen, head) = (cursor, to)
        showBlock()
    }
    /// The letter the cursor is on, where letters are commands.
    func showBlock() {
        let at = cursor, text = storage.mutableString
        let on = session?.block == true && at.length == 0 && at.location < text.length && text.character(at: at.location) != 10
        page.block = on ? text.rangeOfComposedCharacterSequence(at: at.location) : nil
    }
    func keepInSight() { page.keepInSight(head) }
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
        let now = cursor
        head = NSMaxRange(now) == NSMaxRange(chosen) && now.location != chosen.location ? now.location : NSMaxRange(now)
        chosen = now
        showBlock()
        if !putting { session?.moved() }
        session?.pickSoon()
    }
    func clearOfBar() { page.clearOfBar(head) }
    /// The match one has gone to has a colour of its own, which the selection's would hide.
    private func showMatch() { page.isAtMatch = match(at: cursor) != nil }
    /// The first match that ends after a place.
    func match(after place: Int) -> Int { Paper.first(of: matches, after: place) }
    static func first(of all: [NSRange], after place: Int) -> Int {
        var low = 0, high = all.count
        while low < high { let mid = (low + high) / 2; if NSMaxRange(all[mid]) <= place { low = mid + 1 } else { high = mid } }
        return low
    }
    /// The number of the match that is just here.
    func match(at place: NSRange) -> Int? {
        let i = match(after: place.location)
        guard i < matches.count else { return nil }
        // What was found is not selected where letters are commands.
        return matches[i] == place || (place.length == 0 && session?.block == true && matches[i].location == place.location) ? i : nil
    }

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
            // So do the marks.  Whether what is typed beside one belongs to it, the answer says.
            rows[i].looks = rows[i].looks.compactMap { (look: Style) -> Style? in
                var look = look
                let end = look.at + look.length, after = at + range.length
                let a = look.at <= at ? look.at : max(look.at, after) + by, z = end <= at ? end : max(end, after) + by
                look.at = a
                look.length = z - a
                return z > a ? look : nil
            }
        }
        slide(range.location, range.length, text.utf16.count)
        session?.stopFollowing()
    }
    /// The marks go along with the words they are on.
    private func slide(_ at: Int, _ removed: Int, _ added: Int) {
        if said != nil { page.needsDisplay = true }
        if let r = said, NSMaxRange(r) > at { said = r.location >= at + removed ? NSRange(location: r.location + added - removed, length: r.length) : nil }
        let first = match(after: at)
        if first < matches.count { Paper.slide(&matches, from: first, past: at + removed, by: added - removed) }
    }
    /// All in one go, as `matches` tells of each change.
    private static func slide(_ all: inout [NSRange], from first: Int, past end: Int, by: Int) {
        var left = first
        while left < all.count, all[left].location < end { left += 1 }
        all.removeSubrange(first..<left)
        if by != 0 { for i in first..<all.count { all[i].location += by } }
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

    /// The text view is to compose in place of this, or of what is selected.
    func composes(_ place: NSRange) {
        guard before == nil else { return }
        let all = place.location == NSNotFound ? cursor : NSUnionRange(place, cursor)
        let first = lines.starts[lines.line(at: min(all.location, storage.length))], next = lines.line(at: min(NSMaxRange(all), storage.length)) + 1
        let end = next < lines.starts.count ? lines.starts[next] : storage.length
        before = (storage.mutableString.substring(with: NSRange(location: first, length: end - first)), first, storage.length)
    }
    /// The text view has handled something: if that was the end of composing, what it came to is one change.
    func composed() {
        guard let was = before, !page.hasMarkedText() else { return }
        before = nil
        settle(was.text as NSString, was.at, was.length)
        // In the order it was said in, as if it had only now come.
        let left = held
        held = []
        for r in left { take(r) }
    }
    private func settle(_ old: NSString, _ at: Int, _ length: Int) {
        let new = NSRange(location: at, length: max(0, old.length + storage.length - length))
        guard NSMaxRange(new) <= storage.length else { return }
        let (place, text) = difference(old, storage.mutableString.substring(with: new) as NSString)
        undress(at, new.length)
        if place.length == 0 && text.isEmpty { clothe(); return }
        let gone = old.substring(with: place), range = NSRange(location: at + place.location, length: place.length)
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
        return max(was.at, at + storage.length - was.length)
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
        storage.setAttributedString(NSAttributedString(string: text, attributes: page.style))
        page.typingAttributes = page.style
        putting = false
    }

    func take(_ r: Reply) {
        if before != nil { held.append(r); return }
        if let edit = sent.first, edit.id == r.id {
            sent.removeFirst()
            if !agrees(edit, r.change) { rebase(edit, r.change) }
            // Also when the core sees no change, as with a letter typed over the same letter: here it is a new one, without its looks.
            undress(past(edit.at), max(edit.added, edit.removed))
        } else if let c = r.change {
            put(past(c.at), c.removed, c.text)
            if let cursor = c.cursor { page.setSelectedRange(NSRange(location: min(cursor, storage.length), length: 0)); page.scrollRangeToVisible(page.selectedRange()); clearOfBar() }
        }
        if let c = r.change { undress(c) }
        // Before the rows, which are those of the text when all of it is done.  The rest of it is the session's.
        for deed in r.do ?? [] {
            if case .select(let from, let to) = deed { select(from: past(from), to: past(to)) }
            guard case .change(let c) = deed else { continue }
            put(past(c.at), c.removed, c.text)
            undress(c)
            if let cursor = c.cursor { select(from: cursor, to: cursor) }
        }
        if let r = r.rows, r.from + r.removed <= rows.count {
            rows.replaceSubrange(r.from..<(r.from + r.removed), with: r.rows)
            if let old = bare { bare = old.lowerBound..<(old.upperBound + max(0, r.rows.count - r.removed)) }
            strip(r.from..<(r.from + r.rows.count))
            page.needsDisplay = true
        }
        clothe()
        if let id = r.id, id == awaited { go() }
    }

    /// Also where something only went: the letters around it may have come from another line.
    private func undress(_ c: Change) { undress(past(c.at), c.text.utf16.count) }
    private func undress(_ at: Int, _ length: Int) {
        strip(lines.line(at: min(at, storage.length))..<(lines.line(at: min(at + length, storage.length)) + 1))
    }
    private func strip(_ new: Range<Int>) { bare = bare.map { min($0.lowerBound, new.lowerBound)..<max($0.upperBound, new.upperBound) } ?? new }
    private func clothe() {
        guard sent.isEmpty, let all = bare else { return }
        bare = nil
        let starts = lines.starts
        storage.beginEditing()
        for i in all.clamped(to: 0..<min(rows.count, starts.count)) { page.set(NSRange(location: starts[i], length: (i + 1 < starts.count ? starts[i + 1] : storage.length) - starts[i]), rows[i].looks) }
        storage.endEditing()
    }

    private func agrees(_ edit: Edit, _ change: Change?) -> Bool {
        guard let c = change else { return edit.text == edit.was }
        guard c.text.utf16.count - c.removed == edit.added - edit.removed else { return false }
        // With more on its way only the length can be compared; the last answer has the text compared.
        guard sent.isEmpty else { return true }
        let place = NSRange(location: c.at, length: c.text.utf16.count)
        return NSMaxRange(place) <= storage.length && storage.mutableString.substring(with: place) == c.text
    }
    private func rebase(_ edit: Edit, _ change: Change?) {
        let since = sent
        for e in since.reversed() { put(e.at, e.added, e.was) }
        put(edit.at, edit.added, edit.was)
        if let c = change { put(c.at, c.removed, c.text) }
        for e in since { put(e.at, e.removed, e.text) }
    }

    /// Change what is on screen.  Both ends of the selection stay at their letters, and the view where it is.
    private func put(_ at: Int, _ removed: Int, _ text: String) {
        let added = text.utf16.count
        guard removed > 0 || added > 0, at >= 0, removed >= 0, at + removed <= storage.length else { return }
        putting = true
        let cursor = page.selectedRange(), backwards = head == cursor.location
        storage.replaceCharacters(in: NSRange(location: at, length: removed), with: NSAttributedString(string: text, attributes: page.style))
        let stays = kept(cursor, at, removed, added)
        // Not without need: it would forget which end Shift and an arrow move.
        if page.selectedRange() != stays { page.setSelectedRange(stays) }
        (chosen, head) = (stays, backwards ? stays.location : NSMaxRange(stays))
        slide(at, removed, added)
        putting = false
        showBlock()
    }

    /// Where a selection is after a change.  It begins at its first letter and ends after its last; a cursor stays before what is put in at it.
    private func kept(_ r: NSRange, _ at: Int, _ removed: Int, _ added: Int) -> NSRange {
        let end = NSMaxRange(r), after = at + removed
        if r.length == 0 { return NSRange(location: end <= at ? end : end >= after ? end + added - removed : at + added, length: 0) }
        let a = r.location < at ? r.location : r.location >= after ? r.location + added - removed : at + added
        let z = end <= at ? end : end > after ? end + added - removed : at
        // Nothing of it is left: a cursor, and never a selection of something else.
        return NSRange(location: a, length: max(0, z - a))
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
