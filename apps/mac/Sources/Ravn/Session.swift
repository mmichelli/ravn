// A window: the service it talks to, what is on screen, and everything that can be done in it.
import AppKit
import SwiftUI
import UniformTypeIdentifiers

struct Toast { let text: String; var button: String? = nil; var act: () -> Void = {} }

func types(_ ends: [String]) -> [UTType] { ends.compactMap { UTType(filenameExtension: $0) } }

/// What opens over the window.
enum Sheet: Identifiable {
    /// What a recording needs to be asked about.  Without a path it is the one that is open, to find the times in.
    case ask(path: String?, Ask), export, versions([Version])
    var id: String {
        switch self {
        case .ask: return "ask"
        case .export: return "export"
        case .versions: return "versions"
        }
    }
}

@MainActor final class Session: NSObject, ObservableObject {
    @Published private(set) var state: Shown?
    @Published private(set) var isOpen = false
    @Published private(set) var recent: [Recent] = []
    @Published private(set) var exports: [Export] = []
    @Published private(set) var languages: [Language] = []
    @Published private(set) var toast: Toast?
    @Published var sheet: Sheet?
    /// The view goes with the sound, until the user goes somewhere.
    @Published private(set) var following = true
    /// Something the user is told that stays: the core has stopped.
    @Published private(set) var broken = false

    @Published private(set) var finding = false
    @Published private(set) var replacing = false
    /// Counts the times Find was asked for, so that its field takes the keyboard each time.
    @Published private(set) var findAsked = 0
    @Published var what = ""
    @Published var with = ""
    @Published var whole = false
    @Published private(set) var count = ""
    /// Other ways the text spells what is looked for, and those of them that are looked for too.
    @Published private(set) var also: [Also] = []
    @Published private(set) var chosenToo: [String] = []
    /// What was typed is a time in the recording.
    private var moment: Double?

    let service = Service(), player = Player(), paper = Paper()
    /// A file is being opened here, or asked about.
    var taken: Bool { get { opening || sheet != nil } set { opening = newValue } }
    private var opening = false
    private(set) var media: [String] = [], imports: [String] = []
    /// The sound as it is drawn, and when the word being said is said.
    private(set) var waves = Waves()
    @Published private(set) var hasWaves = false
    private(set) var word: (from: Double, to: Double)?
    /// The text or its times have changed since the word was asked about.
    private var wordOld = false
    private(set) lazy var strip = Strip(session: self)
    private(set) lazy var whole = Whole(session: self)
    /// How long the recording is.
    var length: Double { player.length > 0 ? player.length : state?.duration ?? 0 }
    /// The word being said is out of sight, so the way back to it is offered.
    @Published private(set) var isAway = false
    private(set) var window: NSWindow?
    /// Done once the sheet that is up has gone.
    var afterSheet: () -> Void = {}
    private var startAt = 0.0
    private var asksSaid = false
    private var toastTurn = 0, lookTurn = 0, pauseTurn = 0
    /// Another word is looked for, and has not been asked about yet.
    private var unsought = false
    private var beat: Timer?, slow: Timer?
    private var keptPlace: (Int, Double) = (-1, -1)
    private var popover: NSPopover?
    private var closed = false, leaving = false
    private var turnTold = -1

    override init() {
        super.init()
        paper.session = self
        service.heard = { [weak self] r in self?.heard(r) }
        service.died = { [weak self] in self?.died() }
        player.cannot = { [weak self] in
            self?.showPlaying()
            self?.say(t("This computer cannot play the recording. The text can still be corrected."))
        }
        player.over = { [weak self] in
            guard let self else { return }
            // Played to the end: a little back, so that Tab has something to play.
            self.player.seek(self.player.length - max(1, Look.shared.stepBack))
            self.showPlaying()
        }
    }

    /// Begin, and call back when there are words to show.
    func start(_ then: @escaping () -> Void) {
        service.hello { [weak self] r in
            guard let self else { return }
            self.recent = r.recent ?? []
            self.exports = r.exports ?? []
            self.languages = r.languages ?? []
            self.media = r.media ?? []
            self.imports = r.imports ?? []
            self.paper.page.setAccessibilityLabel(t("Transcript"))
            then()
        }
    }

    // ---- the service ----

    /// Ask the core.  What goes wrong is told, unless somebody else sees to it.
    @discardableResult
    func ask(_ cmd: String, _ args: [String: Any] = [:], quiet: Bool = false, then: ((Reply) -> Void)? = nil) -> Int? {
        guard !service.stopped else { return nil }
        return service.send(cmd, args) { [weak self] r in
            if !quiet, r.ok != true, let why = r.error { self?.say(why) }
            then?(r)
        }
    }

    private func heard(_ r: Reply) {
        if let o = r.opened { opened(o) }
        paper.take(r)
        if r.event == "waves", let from = r.from, let heights = r.heights {
            waves.add(from, heights)
            // The first of them: the word being said is to be seen in them too.
            if !hasWaves, !waves.isEmpty { hasWaves = true; showSaid() }
            drawWaves()
        }
        // The times may be others now.
        if r.rows != nil, r.event != nil { wordOld = true; showSaid() }
        if r.change != nil { wordOld = true }
        if let o = r.opened { showStart(o.cursor) }
        if let s = r.state { take(s) }
        if let text = r.toast { say(text) }
        if let d = r.download { askDownload(d.size) }
        if r.change != nil, finding { lookSoon() }
    }

    private func take(_ s: Shown) {
        let was = state
        // It comes with every key, and mostly says what it said before: then nothing is drawn, nor the disk asked.
        if s == was { return }
        state = s
        window?.title = s.title
        if s.path != was?.path || s.unsaved != was?.unsaved { window?.representedURL = FileManager.default.fileExists(atPath: s.path) ? URL(fileURLWithPath: s.path) : nil }
        window?.isDocumentEdited = s.unsaved
        if let path = s.recording, path != was?.recording {
            player.open(path, at: was == nil ? startAt : player.now)
            waves = Waves()
            hasWaves = false
            wordOld = true
            ask("waves", quiet: true)
            showSaid()
        }
        if s.duration != was?.duration { drawWaves() }
    }

    private func died() {
        broken = true
        player.pause()
        showPlaying()
        paper.stop()
    }

    // ---- opening ----

    func open(_ path: String) {
        taken = true
        ask("open", ["path": path]) { [weak self] r in
            self?.taken = false
            if let ask = r.ask { self?.sheet = .ask(path: path, ask) }
        }
    }
    func begin(_ path: String, _ codes: [String], _ people: Int) { ask("begin", ["path": path, "languages": codes, "people": people]) }

    private func opened(_ o: Opened) {
        startAt = o.time
        player.set(speed: o.speed)
        paper.fill(o.text)
        isOpen = true
        window?.toolbar = makeToolbar()
        slow = every(1, #selector(keepPlace))
    }
    /// Once the lines have been laid out, where the user was can be shown.
    private func showStart(_ cursor: Int) {
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.1) { [weak self] in
            guard let self else { return }
            self.window?.makeFirstResponder(self.paper.page)
            let at = NSRange(location: min(cursor, self.paper.storage.length), length: 0)
            self.paper.page.setSelectedRange(at)
            self.paper.page.reveal(at)
        }
    }
    private func every(_ seconds: Double, _ what: Selector) -> Timer {
        let timer = Timer(timeInterval: seconds, target: self, selector: what, userInfo: nil, repeats: true)
        RunLoop.main.add(timer, forMode: .common)
        return timer
    }

    /// Where the user is, for the next save.
    @objc private func keepPlace() {
        guard isOpen, !leaving, !paper.waits, !paper.page.hasMarkedText() else { return }
        let here = (paper.cursor.location, player.now)
        if here != keptPlace { keptPlace = here; ask("place", ["at": here.0, "time": here.1]) }
    }

    /// Anything Ravn opens, or only transcripts made elsewhere.
    func choose(toImport: Bool = false) {
        let panel = NSOpenPanel()
        panel.message = t(toImport ? "Import a transcript" : "Open a recording or a transcript")
        panel.allowedContentTypes = types(toImport ? imports : media + ["ravn"] + imports)
        if panel.runModal() == .OK, let url = panel.url { Delegate.shared.open(url.path, from: self) }
    }

    private func askDownload(_ size: String) {
        guard let window else { return }
        let alert = NSAlert()
        alert.messageText = t("Ravn needs its speech models first")
        alert.informativeText = fill("It downloads {size} from GitHub and Hugging Face, once. After that it needs no connection. Your recording and your text are never sent anywhere.", ["size": size])
        alert.addButton(withTitle: t("Download"))
        alert.addButton(withTitle: t("Not now"))
        let show = { [weak self] in
            alert.beginSheetModal(for: window) { answer in if answer == .alertFirstButtonReturn { self?.ask("download") } }
        }
        // The question about the recording may still be on its way out.
        if sheet == nil && window.attachedSheet == nil { show() } else { afterSheet = { show() } }
    }

    /// Have the core listen for when each word of the text is said.
    @objc func findTimes(_ sender: Any?) { fit([]) }
    func fit(_ codes: [String]) {
        paper.calm { [weak self] in
            self?.ask("fit", codes.isEmpty ? [:] : ["languages": codes]) { r in
                if let ask = r.ask { self?.sheet = .ask(path: nil, ask) }
            }
        }
    }

    /// The banner's button does what the banner says it does.
    func bannerPressed() {
        switch state?.banner?.does {
        case "listen": ask("listen")
        case "fit": fit([])
        case "recording": findRecording()
        default: break
        }
    }
    private func findRecording() {
        let panel = NSOpenPanel()
        panel.message = t("Where is the recording?")
        panel.allowedContentTypes = types(media)
        if panel.runModal() == .OK, let url = panel.url { ask("recording", ["path": url.path]) }
    }

    /// Other colours were chosen: the page and all that is around it take them on.
    func wear() { paper.wear(); drawWaves(); objectWillChange.send() }

    // ---- telling ----

    func say(_ text: String, button: String? = nil, act: @escaping () -> Void = {}) {
        withAnimation(Motion.animation) { toast = Toast(text: text, button: button, act: act) }
        toastTurn += 1
        let turn = toastTurn
        announce(text)
        DispatchQueue.main.asyncAfter(deadline: .now() + (button == nil ? 5 : 8)) { [weak self] in
            guard let self, self.toastTurn == turn else { return }
            withAnimation(Motion.animation) { self.toast = nil }
        }
    }
    func toastPressed() { let act = toast?.act; toast = nil; act?() }
    /// Said by VoiceOver, when it is on.
    private func announce(_ text: String) {
        guard let window, NSWorkspace.shared.isVoiceOverEnabled else { return }
        NSAccessibility.post(element: window, notification: .announcementRequested, userInfo: [.announcement: text, .priority: NSAccessibilityPriorityLevel.medium.rawValue])
    }

    /// The cursor has moved.  The margin is drawn, so who is speaking is said when the turn is another.
    func moved() {
        if finding { showCount() }
        let line = paper.lines.line(at: paper.cursor.location)
        guard line != turnTold, NSWorkspace.shared.isVoiceOverEnabled, paper.rows.indices.contains(line) else { return }
        turnTold = line
        announce([name(of: paper.rows[line].who), paper.rows[line].time].filter { !$0.isEmpty }.joined(separator: ", "))
    }
    private func name(of who: Int?) -> String { state?.people.first { $0.who == who }?.name ?? "" }

    // ---- the sound ----

    @objc func playStop(_ sender: Any?) {
        guard isOpen, state?.recording != nil else { return }
        if player.playing {
            player.pause()
            let back = Look.shared.stepBack * player.speed
            if back > 0 { player.seek(player.now - back) }
        } else {
            following = true
            player.play()
        }
        showPlaying()
    }
    @objc func playHere(_ sender: Any?) {
        paper.calm { [weak self] in
            guard let self, self.state?.recording != nil else { return }
            self.ask("time", ["at": self.paper.cursor.location]) { [weak self] r in
                guard let self, let time = r.time else { return }
                self.player.seek(time)
                self.player.play()
                self.following = true
                self.showPlaying()
            }
        }
    }
    @objc func fiveBack(_ sender: Any?) { skip(-5) }
    @objc func fiveOn(_ sender: Any?) { skip(5) }
    private func skip(_ by: Double) { player.seek(player.now + by); showSaid(); drawWaves() }
    @objc func slower(_ sender: Any?) { change(speed: -0.1) }
    @objc func faster(_ sender: Any?) { change(speed: 0.1) }
    private func change(speed by: Double) {
        player.set(speed: ((player.speed + by) * 10).rounded() / 10)
        ask("settings", ["speed": player.speed])
    }
    /// The user has taken hold of the place in the recording.
    func go(to time: Double) {
        following = true
        player.seek(length > 0 ? min(time, length) : time)
        showSaid(go: true)
        drawWaves()
    }
    @objc func backToSound(_ sender: Any?) { following = true; showSaid(go: true) }
    func stopFollowing() { if following { following = false }; showAway() }
    /// The way back is offered while something plays and the word being said cannot be seen.
    private func showAway() {
        let away = !following && player.playing && (paper.said.map { !paper.page.sees($0) } ?? false)
        if away != isAway { withAnimation(Motion.animation) { isAway = away } }
    }

    /// The strip and the slider again.
    private func drawWaves() {
        strip.needsDisplay = true
        whole.needsDisplay = true
    }

    /// The clock runs only while something plays.
    private func showPlaying() {
        player.tick()
        if player.playing, beat == nil { beat = every(0.04, #selector(tick)) }
        if !player.playing { beat?.invalidate(); beat = nil }
        strip.run(player.playing)
        whole.needsDisplay = true
        showSaid()
    }
    @objc private func tick() {
        player.tick()
        whole.moved()
        showSaid()
    }

    /// Mark the word that is being said, and keep it in sight while the view follows.
    private func showSaid(go: Bool = false) {
        // One question at a time: the next tick asks again.  What the user asked for is always asked.
        guard isOpen, go || !asksSaid else { return }
        // Nor is there anything to ask while the same word is being said.
        let now = player.now
        if !go, !wordOld, paper.said != nil, let word, now >= word.from, now < word.to { showAway(); return }
        asksSaid = true
        wordOld = false
        ask("said", ["time": now]) { [weak self] r in
            guard let self else { return }
            self.asksSaid = false
            if let times = r.times, times.count == 2 { self.word = (from: times[0], to: times[1]) } else { self.word = nil }
            self.strip.needsDisplay = true
            let place = r.place.flatMap { self.paper.now($0) }
            if place == self.paper.said && !go { self.showAway(); return }
            self.paper.said = place
            self.showAway()
            if let place, self.following { self.paper.page.reveal(place, always: go) }
        }
    }

    // ---- the text ----

    /// In a field and not in the transcript: undo is the field's own there.
    private var elsewhere: Bool { (window?.firstResponder as? NSTextView).map { $0 !== paper.page } ?? false }
    @objc func stepBack(_ sender: Any?) {
        if elsewhere { NSApp.sendAction(Selector(("undo:")), to: nil, from: sender); return }
        paper.calm { [weak self] in self?.stopFollowing(); self?.paper.change("undo") }
    }
    @objc func stepOn(_ sender: Any?) {
        if elsewhere { NSApp.sendAction(Selector(("redo:")), to: nil, from: sender); return }
        paper.calm { [weak self] in self?.stopFollowing(); self?.paper.change("redo") }
    }

    private func jump(_ at: Int, _ length: Int = 0) { stopFollowing(); paper.select(at, length) }
    @objc func turnBefore(_ sender: Any?) { goTurn(false) }
    @objc func turnAfter(_ sender: Any?) { goTurn(true) }
    private func goTurn(_ on: Bool) {
        paper.calm { [weak self] in
            guard let self else { return }
            let starts = self.paper.lines.starts, at = self.paper.cursor.location, line = self.paper.lines.line(at: at)
            // Back goes to the start of this turn first.
            let to = on ? line + 1 : (at > starts[line] ? line : line - 1)
            self.jump(starts[min(max(to, 0), starts.count - 1)])
        }
    }
    @objc func nextDoubt(_ sender: Any?) { goDoubt(back: false) }
    @objc func doubtBefore(_ sender: Any?) { goDoubt(back: true) }
    private func goDoubt(back: Bool) {
        paper.calm { [weak self] in
            guard let self else { return }
            self.ask("doubt", ["at": self.paper.cursor.location, "back": back]) { [weak self] r in
                guard let self, let place = r.place.flatMap({ self.paper.now($0) }) else { return }
                self.jump(place.location, place.length)
                self.window?.makeFirstResponder(self.paper.page)
            }
        }
    }
    @objc func checkedHere(_ sender: Any?) { check(true) }
    @objc func notCheckedHere(_ sender: Any?) { check(false) }
    private func check(_ on: Bool) {
        paper.calm { [weak self] in
            guard let self else { return }
            self.ask("check", ["at": self.paper.cursor.location, "on": on])
            if on { self.goTurn(true) }
        }
    }
    @objc func firstUnchecked(_ sender: Any?) {
        guard let line = paper.rows.firstIndex(where: { !$0.checked }), paper.lines.starts.indices.contains(line) else { say(t("All of it is checked.")); return }
        jump(paper.lines.starts[line])
        window?.makeFirstResponder(paper.page)
    }

    // ---- who is speaking ----

    /// ⌘1 to ⌘9: the turn with the cursor, or those selected.
    @objc func giveTo(_ sender: NSMenuItem) {
        let n = sender.tag
        guard let people = state?.people else { return }
        guard people.indices.contains(n - 1) else { say(fill("There is no speaker {n}. Click in the margin to add one.", ["n": String(n)])); return }
        paper.calm { [weak self] in
            guard let self else { return }
            self.ask("speaker", self.paper.span.merging(["who": people[n - 1].who]) { $1 })
        }
    }
    @objc func whoHere(_ sender: Any?) {
        paper.calm { [weak self] in
            guard let self, self.isOpen else { return }
            let place = NSRange(location: self.paper.cursor.location, length: 0)
            self.paper.page.reveal(place)
            let box = self.paper.page.box(at: place)
            self.who(at: place.location, beside: NSPoint(x: self.paper.page.textContainerOrigin.x - 20, y: box.midY))
        }
    }
    /// Who says this?  Asked in the margin beside the turn.
    func who(at place: Int, beside point: NSPoint) {
        guard let state, isOpen else { return }
        let line = paper.lines.line(at: place)
        guard paper.rows.indices.contains(line) else { return }
        let start = paper.lines.starts[line], who = paper.rows[line].who
        popover?.close()
        stopFollowing()
        paper.page.setSelectedRange(NSRange(location: start, length: 0))
        let pop = NSPopover()
        pop.behavior = .transient
        pop.animates = Motion.moves
        let give = { [weak self, weak pop] (cmd: String, args: [String: Any]) -> Void in
            pop?.close()
            self?.paper.calm { _ = self?.ask(cmd, args) }
        }
        let content = NSHostingController(rootView: WhoView(people: state.people, now: who,
            give: { give("speaker", ["from": start, "to": start, "who": $0]) },
            somebody: { give("somebody", ["from": start, "to": start, "text": $0]) },
            rename: { [weak self, weak pop] name in
                guard let who else { return }
                pop?.close()
                let first = state.people.first { $0.who == who }?.known == nil
                self?.paper.calm { self?.ask("rename", ["who": who, "text": name]) { r in if first, r.ok == true { self?.offerToKnow(name) } } }
            },
            know: { [weak self, weak pop] on in
                guard let who else { return }
                pop?.close()
                self?.know(who, on)
            }))
        content.sizingOptions = .preferredContentSize
        pop.contentViewController = content
        pop.show(relativeTo: NSRect(x: point.x, y: point.y - 1, width: 2, height: 2), of: paper.page, preferredEdge: .maxY)
        popover = pop
    }

    /// The times of the words are not known: they are never shown, and Ravn does not know where to listen.
    var untimed: Bool { paper.rows.first?.time.isEmpty ?? false }
    /// Somebody who was only a number has been given a name.
    private func offerToKnow(_ name: String) {
        let name = name.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard let state, state.recording != nil, !untimed, let person = state.people.first(where: { $0.name.lowercased() == name }), person.known == false else { return }
        say(fill("Know the voice of {name} in later recordings?", ["name": person.name]), button: t("Know it")) { [weak self] in self?.know(person.who, true) }
    }
    /// Learn somebody's voice from what they say here, or forget it.  The core says itself how the learning went.
    private func know(_ who: Int, _ on: Bool) {
        let name = self.name(of: who)
        ask("know", ["who": who, "on": on]) { [weak self] r in
            if !on, r.ok == true { self?.say(fill("The voice of {name} is forgotten.", ["name": name])) }
        }
    }

    // ---- find and replace ----

    @objc func find(_ sender: Any?) { showFind(replace: false) }
    @objc func findAndReplace(_ sender: Any?) { showFind(replace: true) }
    private func showFind(replace: Bool) {
        guard isOpen else { return }
        let chosen = paper.cursor
        if !elsewhere, chosen.length > 0 {
            let text = paper.storage.mutableString.substring(with: chosen)
            if !text.contains("\n") { what = text }
        }
        replacing = replace
        finding = true
        findAsked += 1
        look(go: false)
    }
    func endFind() {
        guard finding else { return }
        finding = false
        unsought = false
        paper.matches = []
        window?.makeFirstResponder(paper.page)
    }
    /// Another word is looked for: what was chosen beside the old one is of no use.
    func sought() {
        chosenToo = []
        // An answer about the old one is of no use either.
        lookTurn += 1
        unsought = true
        lookSoon()
    }
    /// Look when the typing has paused, here or in the text: going through ten hours for every key would be felt.
    private func lookSoon() {
        pauseTurn += 1
        let turn = pauseTurn
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.2) { [weak self] in
            guard let self, turn == self.pauseTurn else { return }
            self.look(go: self.unsought)
        }
    }
    /// Take another way the text spells it along, or leave it.
    func take(along word: String, _ on: Bool) {
        chosenToo.removeAll { $0 == word }
        if on { chosenToo.append(word) }
        look(go: true)
    }
    /// Look again.  With `go`, to the first match from the cursor on, or to the time that was typed.
    func look(go: Bool, then: (() -> Void)? = nil) {
        guard finding else { return }
        lookTurn += 1
        // What was to be looked for soon is looked for now.
        pauseTurn += 1
        unsought = false
        let turn = lookTurn
        ask("find", ["text": what, "whole": whole, "also": chosenToo]) { [weak self] r in
            guard let self, turn == self.lookTurn, self.finding else { return }
            let places = (r.places ?? []).compactMap { self.paper.now($0) }
            self.also = r.also ?? []
            self.moment = r.time
            self.paper.matches = r.time == nil ? places : []
            if go, let time = r.time {
                self.player.seek(time)
                if let place = places.first { self.jump(place.location, place.length) }
                self.showSaid()
            } else if go { self.goMatch(true, orHere: true) }
            self.showCount()
            then?()
        }
    }
    private func showCount() {
        let all = paper.matches.count, new: String
        if let moment { new = clock(moment) }
        else if what.isEmpty { new = "" }
        else if all == 0 { new = t("None") }
        else if let i = paper.match(at: paper.cursor) { new = fill("{n} of {all}", ["n": String(i + 1), "all": String(all)]) }
        else { new = String(all) }
        // The window is drawn again when it is set, also to what it was.
        if new != count { count = new }
    }
    @objc func findNext(_ sender: Any?) { goMatch(true) }
    @objc func findBefore(_ sender: Any?) { goMatch(false) }
    private func goMatch(_ on: Bool, orHere: Bool = false) {
        // Return, pressed before the typing had paused.
        if unsought || (moment != nil && !orHere) { look(go: true); return }
        let all = paper.matches, at = paper.cursor.location
        guard !all.isEmpty else { showCount(); return }
        // The first one that begins here or later; round to the other end when there is none.
        var i = paper.match(after: at)
        if i < all.count, all[i].location < at { i += 1 }
        if !on { i -= 1 } else if !orHere, i < all.count, all[i].location == at { i += 1 }
        let to = all[(i + all.count) % all.count]
        jump(to.location, to.length)
        showCount()
    }
    func replace(all: Bool) {
        paper.calm { [weak self] in
            guard let self, !self.what.isEmpty else { return }
            var args: [String: Any] = ["text": self.what, "whole": self.whole, "with": self.with, "also": self.chosenToo]
            if all {
                self.stopFollowing()
                self.paper.change("replace", args) { [weak self] r in
                    // What was replaced is spelled one way now: other offers.
                    self?.chosenToo = []
                    self?.look(go: false)
                    if let n = r.count, n > 0 { self?.say(fill("Replaced in {n} places. ⌘Z takes it back.", ["n": String(n)])) }
                }
                return
            }
            // The one that is chosen; if none is, go to the next.
            guard !self.unsought, self.paper.match(at: self.paper.cursor) != nil else { self.goMatch(true, orHere: true); return }
            args["only"] = self.paper.cursor.location
            self.paper.change("replace", args) { [weak self] _ in self?.look(go: false) { self?.goMatch(true, orHere: true) } }
        }
    }

    // ---- out ----

    @objc func showExport(_ sender: Any?) { if isOpen { sheet = .export } }
    func save(as to: Export) {
        sheet = nil
        afterSheet = { [weak self] in
            guard let self, let state = self.state, let window = self.window else { return }
            let panel = NSSavePanel()
            panel.title = t("Export")
            panel.directoryURL = URL(fileURLWithPath: state.path).deletingLastPathComponent()
            panel.nameFieldStringValue = "\(state.title).\(to.extension)"
            panel.allowedContentTypes = types([to.extension])
            panel.beginSheetModal(for: window) { [weak self] answer in
                guard answer == .OK, let url = panel.url else { return }
                // What was typed last is asked before this is, so it is in the file.
                self?.paper.calm {
                    self?.ask("export", ["to": to.to, "path": url.path]) { r in
                        guard r.ok == true else { return }
                        self?.say(fill("Saved {name}", ["name": url.lastPathComponent]), button: t("Show it")) { NSWorkspace.shared.activateFileViewerSelecting([url]) }
                    }
                }
            }
        }
    }
    @objc func quote(_ sender: Any?) {
        paper.calm { [weak self] in
            guard let self, self.isOpen else { return }
            guard self.paper.cursor.length > 0 else { self.say(t("Select what you want to quote first.")); return }
            self.ask("quote", self.paper.span) { [weak self] r in
                guard let text = r.text else { return }
                NSPasteboard.general.clearContents()
                NSPasteboard.general.setString(text, forType: .string)
                self?.say(t("Copied, with who said it and when."))
            }
        }
    }
    @objc func earlier(_ sender: Any?) {
        ask("versions") { [weak self] r in
            let all = r.versions ?? []
            if all.isEmpty { self?.say(t("There is no earlier version yet. Ravn keeps one for every hour you work.")) } else { self?.sheet = .versions(all) }
        }
    }
    func restore(_ version: Version) {
        sheet = nil
        ask("restore", ["path": version.path]) { r in if let path = r.path { Delegate.shared.open(path) } }
    }
    /// A sheet has gone.
    func sheetGone() { let next = afterSheet; afterSheet = {}; next() }
}

// ---- the window ----

extension Session: NSWindowDelegate, NSMenuItemValidation, NSToolbarDelegate, NSToolbarItemValidation {
    func show() {
        guard window == nil else { return }
        let w = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 1000, height: 760), styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        w.isReleasedWhenClosed = false
        // What macOS keeps to open windows again has pictures of them.  What was said is not for that.
        w.isRestorable = false
        w.title = "Ravn"
        w.contentMinSize = NSSize(width: 560, height: 420)
        let content = NSHostingView(rootView: WindowView(session: self, player: player))
        content.sizingOptions = []
        w.contentView = content
        w.delegate = self
        w.center()
        window = w
        Delegate.shared.place(w)
        w.makeKeyAndOrderFront(nil)
    }

    func windowShouldClose(_ sender: NSWindow) -> Bool {
        if closed || !isOpen || service.stopped { return true }
        leave { _ in }
        return false
    }
    /// Close when all is saved.  When it cannot be, the user is asked; `then` is told whether the window has gone.
    func leave(_ then: @escaping (Bool) -> Void) {
        if closed || !isOpen || service.stopped { shut(); then(true); return }
        guard !leaving else { then(false); return }
        paper.calm { [weak self] in
            guard let self else { return }
            // The core stopped while this waited: there is nothing left to ask.
            if self.service.stopped { self.shut(); then(true); return }
            self.ask("place", ["at": self.paper.cursor.location, "time": self.player.now], quiet: true)
            self.leaving = true
            self.ask("close", quiet: true) { [weak self] r in
                guard let self else { return }
                self.leaving = false
                if r.ok == true || self.service.stopped { self.shut(); then(true); return }
                then(false)
                self.askLose(r.error ?? "")
            }
        }
    }
    private func shut() { closed = true; window?.close() }
    private func askLose(_ why: String) {
        guard let window else { return }
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = t("Your last changes are not saved")
        alert.informativeText = why
        alert.addButton(withTitle: t("Keep it open"))
        alert.addButton(withTitle: t("Close anyway")).hasDestructiveAction = true
        alert.beginSheetModal(for: window) { [weak self] answer in
            if answer == .alertSecondButtonReturn { self?.ask("close", ["lose": true], quiet: true) { _ in self?.shut() } }
        }
    }
    func windowWillClose(_ notification: Notification) {
        closed = true
        popover?.close()
        beat?.invalidate()
        slow?.invalidate()
        strip.run(false)
        player.close()
        service.end()
        Delegate.shared.gone(self)
        // Window and view know each other: let go of both, and of the text, once this is over.
        DispatchQueue.main.async { self.window?.contentView = nil; self.window = nil }
    }

    /// Whether something can be done now.
    private func can(_ action: Selector?) -> Bool {
        guard let action else { return false }
        if action == #selector(stepBack(_:)) { return elsewhere || state?.undo == true }
        if action == #selector(stepOn(_:)) { return elsewhere || state?.redo == true }
        if [#selector(playStop(_:)), #selector(playHere(_:)), #selector(fiveBack(_:)), #selector(fiveOn(_:)), #selector(findTimes(_:))].contains(action) { return isOpen && state?.recording != nil }
        if action == #selector(findNext(_:)) || action == #selector(findBefore(_:)) { return finding }
        if action == #selector(backToSound(_:)) { return isAway }
        return isOpen && !broken
    }
    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        if item.action == #selector(playStop(_:)) { item.title = t(player.playing ? "Stop (Tab)" : "Play (Tab)") }
        if item.action == #selector(giveTo(_:)) {
            let people = state?.people ?? []
            item.title = people.indices.contains(item.tag - 1) ? people[item.tag - 1].name : fill("Speaker {n}", ["n": String(item.tag)])
        }
        return can(item.action)
    }
    func validateToolbarItem(_ item: NSToolbarItem) -> Bool { can(item.action) || item.action == #selector(Delegate.choose(_:)) }

    private static let buttons: [(id: String, icon: String, name: String, tip: String, action: Selector)] = [
        ("open", "folder", "Open…", "Open a recording or a transcript (⌘O)", #selector(Delegate.choose(_:))),
        ("undo", "arrow.uturn.backward", "Undo", "Undo (⌘Z)", #selector(Session.stepBack(_:))),
        ("redo", "arrow.uturn.forward", "Redo", "Redo (⇧⌘Z)", #selector(Session.stepOn(_:))),
        ("find", "magnifyingglass", "Find", "Find (⌘F)", #selector(Session.find(_:))),
        ("export", "square.and.arrow.up", "Export", "Save the text for another program (⌘E)", #selector(Session.showExport(_:))),
    ]
    func makeToolbar() -> NSToolbar {
        let bar = NSToolbar(identifier: "no.michelli.Ravn.transcript")
        bar.delegate = self
        bar.displayMode = .iconOnly
        return bar
    }
    func toolbarDefaultItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        [NSToolbarItem.Identifier("open"), NSToolbarItem.Identifier("undo"), NSToolbarItem.Identifier("redo"), .flexibleSpace, NSToolbarItem.Identifier("find"), NSToolbarItem.Identifier("export")]
    }
    func toolbarAllowedItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] { toolbarDefaultItemIdentifiers(toolbar) }
    func toolbar(_ toolbar: NSToolbar, itemForItemIdentifier itemIdentifier: NSToolbarItem.Identifier, willBeInsertedIntoToolbar flag: Bool) -> NSToolbarItem? {
        guard let b = Session.buttons.first(where: { $0.id == itemIdentifier.rawValue }) else { return nil }
        let item = NSToolbarItem(itemIdentifier: itemIdentifier)
        item.label = t(b.name)
        item.toolTip = t(b.tip)
        item.image = NSImage(systemSymbolName: b.icon, accessibilityDescription: t(b.name))
        item.isBordered = true
        item.action = b.action
        return item
    }
}
