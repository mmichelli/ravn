// A window: the service it talks to, what is on screen, and everything that can be done in it.
import AppKit
import SwiftUI
import UniformTypeIdentifiers

struct Toast { let text: String; var button: String? = nil; var act: () -> Void = {} }

func types(_ ends: [String]) -> [UTType] { ends.compactMap { UTType(filenameExtension: $0) } }

/// What opens over the window.
enum Sheet: Identifiable {
    /// What a recording needs to be asked about.  Without a path it is the one that is open, to find the times in.
    case ask(path: String?, Ask), export, versions([Version]), palette
    var id: String {
        switch self {
        case .ask: return "ask"
        case .export: return "export"
        case .versions: return "versions"
        case .palette: return "palette"
        }
    }
}

/// What can stand on the bar, one at a time: the times, how the whole text is set, and what is selected.
enum Card { case timing, dress, picked }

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
    /// Only for the word that is looked for now.
    var wholeForNow = false
    @Published private(set) var count = ""
    /// Other ways the text spells what is looked for, and those of them that are looked for too.
    @Published private(set) var also: [Also] = []
    @Published private(set) var chosenToo: [String] = []
    /// What was typed is a time in the recording.
    private var moment: Double?

    @Published private(set) var card: Card?
    /// There is a picture, and it can be shown.
    @Published private(set) var hasPicture = false
    private var showsVideo = true, showsSubtitles = true

    let service = Service(), player = Player(), paper = Paper(), film = Film()
    private(set) lazy var beside = Beside(text: paper.scroll, film: film)
    /// While the same subtitle, or none, is on the picture.
    private var caption: (from: Double, to: Double)?
    private var asksCaption = false, captionOld = false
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
    private(set) lazy var slider = Whole(session: self)
    /// How long the recording is.
    var length: Double { player.length > 0 ? player.length : state?.duration ?? 0 }
    /// The word being said is out of sight, so the way back to it is offered.
    @Published private(set) var isAway = false
    private(set) var window: NSWindow?
    /// Done once the sheet that is up has gone.
    var afterSheet: () -> Void = {}
    private var startAt = 0.0
    private var asksSaid = false
    private var toastTurn = 0, lookTurn = 0, pauseTurn = 0, pickTurn = 0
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
        film.session = self
        player.pictured = { [weak self] in self?.showFilm() }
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
            (self.showsVideo, self.showsSubtitles) = (Look.shared.video, Look.shared.subtitles)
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
        if let on = r.block { block = on }
        if let more = r.waits { halfway = more }
        if let on = r.mark { marked = on }
        if r.event == "waves", let from = r.from, let heights = r.heights {
            waves.add(from, heights)
            // The first of them: the word being said is to be seen in them too.
            if !hasWaves, !waves.isEmpty { hasWaves = true; showSaid() }
            drawWaves()
        }
        // The times may be others now.
        if r.rows != nil, r.event != nil { wordOld = true; showSaid() }
        if r.edits { wordOld = true }
        if let o = r.opened { showStart(o.cursor) }
        if let s = r.state { take(s) }
        // What is wrong in the file of keys is told to every window's core, and to the user once.
        if let text = r.toast, r.keys == nil || window == nil || NSApp.orderedWindows.first(where: { $0.delegate is Session }) === window { say(text) }
        if let d = r.download { askDownload(d.size) }
        if r.edits, finding { lookSoon() }
        if r.edits || r.rows != nil { showSubtitle(anew: true) }
    }

    private func take(_ s: Shown) {
        let was = state
        // It comes with every key, and mostly says what it said before: then nothing is drawn, nor the disk asked.
        if s == was { return }
        state = s
        window?.title = s.title
        if s.path != was?.path || s.unsaved != was?.unsaved { window?.representedURL = FileManager.default.fileExists(atPath: s.path) ? URL(fileURLWithPath: s.path) : nil }
        window?.isDocumentEdited = s.unsaved
        showDoing()
        showDoubtful()
        if let path = s.recording, path != was?.recording {
            player.open(path, at: was == nil ? startAt : player.now)
            waves = Waves()
            hasWaves = false
            wordOld = true
            ask("waves", quiet: true)
            showFilm()
            showSaid()
        }
        if s.dress != paper.page.dress {
            paper.set(s.dress)
            if was != nil { paper.page.reveal(paper.cursor); paper.clearOfBar() }
        }
        if s.duration != was?.duration { drawWaves() }
    }

    /// What Ravn is doing, or how far the text is checked.  The doubtful words are counted beside Find.
    private var doing: String {
        state?.note ?? ""
    }

    private func died() {
        broken = true
        (busy, early) = (false, [])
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
            self.paper.showBlock()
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
        panel.message = t("Choose recording")
        panel.allowedContentTypes = types(media)
        guard panel.runModal() == .OK, let url = panel.url else { return }
        let before = state?.recording
        ask("recording", ["path": url.path]) { [weak self] r in
            // Another one of the same rarely begins at the same moment.
            guard let self, r.ok == true, let before, let state = self.state, state.recording != before, state.not_timed == nil, self.card != .timing else { return }
            self.toggle(.timing)
        }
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

    func playStop() {
        guard isOpen, state?.recording != nil else { return }
        if player.playing {
            player.pause()
            // "Sync" has to be now.
            let back = card == .timing ? 0 : Look.shared.stepBack * player.speed
            if back > 0 { player.seek(player.now - back) }
        } else {
            following = true
            player.play()
        }
        showPlaying()
    }
    func playHere() {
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
    /// The recording goes to where the sentence at the cursor begins, and plays on if it played.
    func goSentence() {
        guard Look.shared.clickGoes, card != .timing, state?.recording != nil else { return }
        paper.calm { [weak self] in
            guard let self, self.paper.cursor.length == 0 else { return }
            self.ask("time", ["at": self.paper.cursor.location, "sentence": true]) { [weak self] r in
                guard let self, let time = r.time else { return }
                self.player.seek(time)
                // The word is marked where it stands: the text must not move under the pointer.
                self.showSaid(go: true, stay: true)
                self.drawWaves()
                self.following = true
            }
        }
    }
    private func skip(_ by: Double) { player.seek(player.now + by); showSaid(); drawWaves() }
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
        slider.needsDisplay = true
    }

    /// The clock runs only while something plays.
    private func showPlaying() {
        player.tick()
        if player.playing, beat == nil { beat = every(0.04, #selector(tick)) }
        if !player.playing { beat?.invalidate(); beat = nil }
        strip.run(player.playing)
        slider.needsDisplay = true
        showSaid()
    }
    @objc private func tick() {
        player.tick()
        slider.moved()
        showSaid()
    }

    /// Mark the word that is being said, and keep it in sight while the view follows.
    private func showSaid(go: Bool = false, stay: Bool = false) {
        showSubtitle()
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
            if let place, self.following, !stay { self.paper.page.reveal(place, always: go) }
        }
    }

    // ---- the picture ----

    /// Show the picture, or only play the sound of it.
    private func showFilm() {
        let size = player.picture, there = size.width > 0 && size.height > 0, on = there && showsVideo
        if hasPicture != there { hasPicture = there }
        if on { film.ratio = size.width / size.height }
        player.show(on: on ? film.picture : nil)
        beside.show(on)
        showSubtitle(anew: true)
    }
    private func toggleVideo() {
        showsVideo.toggle()
        Look.shared.video = showsVideo
        ask("settings", ["video": showsVideo])
        showFilm()
    }
    private func toggleSubtitles() {
        showsSubtitles.toggle()
        Look.shared.subtitles = showsSubtitles
        ask("settings", ["subtitles": showsSubtitles])
        showSubtitle(anew: true)
    }
    /// What is being said, on the picture.  `anew`: also when it is the same one, for it may have been changed.
    private func showSubtitle(anew: Bool = false) {
        guard hasPicture, showsVideo, showsSubtitles, !untimed else { caption = nil; film.show(nil); return }
        if anew { captionOld = true }
        let now = player.now
        if !captionOld, let caption, now >= caption.from, now < caption.to { return }
        guard !asksCaption, !film.isPulled else { return }
        asksCaption = true
        captionOld = false
        ask("subtitle", ["time": now], quiet: true) { [weak self] r in
            guard let self else { return }
            self.asksCaption = false
            // Where nothing is said it is asked again soon.
            self.caption = (from: now, to: r.subtitle?.until ?? now + 0.1)
            if !self.film.isPulled { self.film.show(self.showsVideo && self.showsSubtitles ? r.subtitle : nil) }
            if self.captionOld { self.showSubtitle() }
        }
    }
    /// The subtitle was dragged: those of this turn stand there, or of all that are selected when it is one of them.
    func putSubtitle(_ spot: Int) {
        let now = player.now
        guard let line = paper.said.map({ paper.lines.line(at: $0.location) }) ?? paper.rows.lastIndex(where: { $0.start <= now }) else { return }
        put(line, spot)
    }
    private func put(_ line: Int, _ spot: Int) {
        paper.calm { [weak self] in
            guard let self, self.paper.lines.starts.indices.contains(line) else { return }
            let chosen = self.paper.cursor, lines = self.paper.lines, start = lines.starts[line]
            let some = chosen.length > 0 && lines.line(at: chosen.location) <= line && line <= lines.line(at: NSMaxRange(chosen))
            var turns: [String: Any] = some ? self.paper.span : ["from": start, "to": start]
            turns["spot"] = spot
            self.ask("put", turns)
        }
    }
    /// One step across or up, for the turn the cursor is in or those that are selected.
    private func moveSubtitle(_ across: Int, _ up: Int) {
        let line = paper.lines.line(at: paper.cursor.location)
        guard paper.rows.indices.contains(line) else { return }
        let spot = paper.rows[line].spot, n = spot == 0 ? 1 : spot - 1
        put(line, min(max(n / 3 + up, 0), 2) * 3 + min(max(n % 3 + across, 0), 2) + 1)
    }

    // ---- the cards ----

    private func show(_ new: Card?) { if card != new { withAnimation(Motion.animation) { card = new } } }
    /// The same key takes a card away.
    func toggle(_ one: Card) {
        if card == one { show(nil) } else {
            if one == .timing {
                if let why = state?.not_timed { say(why); return }
                endFind()
            }
            show(one)
        }
        window?.makeFirstResponder(paper.page)
    }
    func escape() {
        if card == .timing || card == .dress { show(nil) } else if finding { endFind() } else { show(nil) }
    }
    /// How high the bar and the card on it are.
    func stands(high: CGFloat) {
        let more = high + 24 > paper.page.covered
        paper.page.covered = high + 24
        if more { paper.clearOfBar() }
    }
    /// The buttons that style what is selected come once the selection rests, and go with it.  Not while finding or timing, which select too.
    func pickSoon() {
        pickTurn += 1
        if paper.cursor.length == 0, card == .picked { show(nil) }
        let turn = pickTurn
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.25) { [weak self] in
            guard let self, turn == self.pickTurn else { return }
            self.rest()
            guard self.paper.cursor.length > 0, !self.finding, self.card != .timing, !self.broken, self.window?.firstResponder === self.paper.page else { return }
            self.show(.picked)
        }
    }
    /// Style what is selected, or the word at the cursor.  Without a name all of it is taken away.
    private func style(_ name: String) {
        paper.calm { [weak self] in
            guard let self else { return }
            self.ask("style", self.paper.span.merging(["text": name]) { $1 })
        }
    }
    /// Set the whole text otherwise.
    func dress(_ change: (inout Dress) -> Void) {
        guard let was = state?.dress else { return }
        var new = was
        change(&new)
        if new != was { ask("dress", ["dress": ["font": new.font, "size": new.size, "apart": new.apart] as [String: Any]]) }
    }

    /// The word at the cursor is said now.
    func sync() {
        paper.calm { [weak self] in
            guard let self else { return }
            self.ask("tie", ["at": self.paper.cursor.location, "time": self.player.now]) { [weak self] _ in self?.timesMoved() }
        }
    }
    /// Move the times of the turns that are selected, or of all.
    func moveTimes(_ by: Double) {
        paper.calm { [weak self] in
            guard let self else { return }
            let some = self.paper.cursor.length > 0 ? self.paper.span : [:]
            self.ask("shift", some.merging(["time": by]) { $1 }) { [weak self] _ in self?.timesMoved() }
        }
    }
    /// Another word may be the one that is said now.
    private func timesMoved() { wordOld = true; showSaid(go: true, stay: true) }

    // ---- everything by its name ----

    /// Do one of the core's actions.
    func run(_ id: String) {
        guard can(id) else { return }
        if let n = Commands.speaker(id) { give(to: n); return }
        switch id {
        case "palette":
            could = Set(Commands.titles.map { $0.id }.filter { can($0) })
            sheet = .palette
        case "open": choose()
        case "import": choose(toImport: true)
        case "export": sheet = .export
        case "play": playStop()
        case "play-here": playHere()
        case "back": skip(-5)
        case "on": skip(5)
        case "slower": change(speed: -0.1)
        case "faster": change(speed: 0.1)
        case "undo", "redo": step(id)
        case "find": showFind(replace: false)
        case "replace": showFind(replace: true)
        case "find-next": goMatch(true)
        case "find-back": goMatch(false)
        case "place-back": goPlace(false)
        case "place-on": goPlace(true)
        case "doubt": goDoubt(back: false)
        case "doubt-back": goDoubt(back: true)
        case "checked": check(true)
        case "unchecked": check(false)
        case "go-on": firstUnchecked()
        case "quote": quote()
        case "bold", "italic", "underline": style(id)
        case "mark-yellow", "mark-green", "mark-blue": style(String(id.dropFirst(5)))
        case "plain": style("")
        case "style": toggle(.dress)
        case "larger": dress { $0.size += 1 }
        case "smaller": dress { $0.size -= 1 }
        case "usual-size": dress { $0.size = Dress().size }
        case "timing": toggle(.timing)
        case "fit": fit([])
        case "another": findRecording()
        case "video": toggleVideo()
        case "subtitles": toggleSubtitles()
        case "subtitle-up": moveSubtitle(0, 1)
        case "subtitle-down": moveSubtitle(0, -1)
        case "subtitle-left": moveSubtitle(-1, 0)
        case "subtitle-right": moveSubtitle(1, 0)
        case "earlier": earlier()
        case "close": window?.performClose(nil)
        default: Delegate.shared.run(id)
        }
    }
    /// Whether it can be done now.
    func can(_ id: String) -> Bool {
        if window?.attachedSheet != nil { return false }
        if Commands.ofTheApp.contains(id) { return true }
        guard isOpen, !broken else { return false }
        switch id {
        case "undo": return elsewhere || state?.undo == true
        case "redo": return elsewhere || state?.redo == true
        case "play", "play-here", "back", "on", "slower", "faster", "fit": return state?.recording != nil
        case "video": return hasPicture
        case "subtitles": return hasPicture && showsVideo && !untimed
        case "subtitle-up", "subtitle-down", "subtitle-left", "subtitle-right": return hasPicture && showsVideo && showsSubtitles && !untimed
        default: return true
        }
    }
    @objc func command(_ sender: Any?) {
        if let id = (sender as? NSMenuItem)?.representedObject as? String ?? (sender as? NSToolbarItem)?.itemIdentifier.rawValue { run(id) }
    }
    /// What can be done now, for what was typed: best first, and people by their names.
    func actions(_ typed: String, then: @escaping ([Found]) -> Void) {
        let people = state?.people ?? []
        var names: [String: Any] = [:]
        // The list itself lies over the window by now.
        for (id, _) in Commands.titles {
            let n = Commands.speaker(id)
            if !could.contains(id) || (n ?? 0) > people.count { names[id] = NSNull() }
            else if let n { names[id] = fill("Change speaker to {name}", ["name": people[n - 1].name]) }
        }
        ask("actions", ["text": typed, "mac": true, "names": names]) { r in then(r.actions ?? []) }
    }
    /// What could be done when the list was asked for.
    private var could: Set<String> = []

    // ---- editing with the keys ----

    /// The cursor covers a letter, as in Vim outside insert.
    private(set) var block = false { didSet { if block != oldValue { paper.showBlock() } } }
    /// A command of Vim's is half pressed.
    private var halfway = false
    /// Emacs' mark is set: what moves the cursor selects.
    private(set) var marked = false
    /// An answer about a key is waited for, and these have been pressed since.
    private var busy = false, early: [NSEvent] = []
    /// What the clipboard counted when a deletion or a copy was put there.
    private var copied = -1

    var inText: Bool { isOpen && !broken && window?.firstResponder === paper.page }
    /// This window's core is to know the keys, and says what they are.
    func readKeys() {
        ask("keymap", ["mac": true]) { [weak self] r in
            Commands.shared.take(r)
            self?.rest()
        }
    }

    /// A key, first of all.  False: it goes where it would have gone.
    func press(_ event: NSEvent) -> Bool {
        if busy { early.append(event); return true }
        return take(event)
    }
    private func take(_ event: NSEvent) -> Bool {
        guard inText, let key = Commands.shared.forHands(event), block || halfway || marked || key.always else {
            // Where letters are commands, one without a name does not reach the text either.
            return Commands.shared.handle(event, in: self) || (block && inText && !Commands.shared.harmless(event))
        }
        about("press", ["key": key.key, "typed": key.typed, "mac": true]) { [weak self] r in
            guard let self else { return }
            if r.taken == true { self.perform(r.do ?? []); return }
            self.busy = false
            if !Commands.shared.handle(event, in: self) { self.pass(event) }
            self.goOn()
        }
        return true
    }
    /// One of the commands that only edit text or move in it.
    func hand(_ id: String) { about("run", ["text": id]) { [weak self] r in self?.perform(r.do ?? []) } }
    /// Ask about what is selected once the text on screen is the core's.  Keys wait until it has been done.
    private func about(_ cmd: String, _ args: [String: Any], then: @escaping (Reply) -> Void) {
        busy = true
        paper.calm { [weak self] in
            guard let self else { return }
            self.ask(cmd, self.paper.ends.merging(args) { $1 }, quiet: true, then: then)
        }
    }
    /// The keys that came meanwhile, in order.
    private func goOn() {
        while !busy, !early.isEmpty {
            let event = early.removeFirst()
            if !take(event) { pass(event) }
        }
    }
    /// It is nobody's: where it would have gone.
    private func pass(_ event: NSEvent) {
        if block, inText, !Commands.shared.harmless(event) { return }
        if !event.modifierFlags.intersection([.command, .control]).isEmpty, NSApp.mainMenu?.performKeyEquivalent(with: event) == true { return }
        (NSApp.keyWindow ?? window)?.sendEvent(event)
    }

    /// The text and the selection are as they are to be; the rest of it is done here.
    private func perform(_ all: [Deed]) {
        var moved = false
        for deed in all {
            switch deed {
            case .select, .change: moved = true
            case .copy(let text):
                NSPasteboard.general.clearContents()
                NSPasteboard.general.setString(text, forType: .string)
                copied = NSPasteboard.general.changeCount
            case .paste(let after, let count):
                // The answer goes on from here.
                let ours = NSPasteboard.general.changeCount == copied, text = ours ? "" : NSPasteboard.general.string(forType: .string) ?? ""
                about("paste", ["text": text, "kept": ours, "on": after, "count": count]) { [weak self] r in self?.perform(r.do ?? []) }
                return
            case .run(let id): run(id)
            case .rows(let n, let on): rows(n, on); moved = true
            case .halves(let n, let on): rows(n * paper.page.half(at: paper.head), on); moved = true
            case .find(let text, let on):
                if !whole { (whole, wholeForNow) = (true, true) }
                (what, chosenToo) = (text, [])
                goAgain(on)
                lookSoon()
            case .middle: stopFollowing(); paper.page.center(paper.head)
            }
        }
        if moved { stopFollowing(); paper.keepInSight() }
        rest { [weak self] in
            self?.busy = false
            self?.goOn()
        }
    }
    private func rows(_ n: Int, _ on: Bool) {
        let from = paper.ends["from"] as? Int ?? paper.head
        let to = paper.page.rows(n, from: paper.head, letters: block && !on, stays: block)
        paper.select(from: on ? from : to, to: to)
    }
    /// The cursor has come to rest: the core puts it on a letter where it belongs on one, and remembers where one was before a jump.
    func rest(_ then: (() -> Void)? = nil) {
        // Without somebody waiting it is of no use while more is on its way.
        guard isOpen, !broken, then != nil || (!busy && !paper.waits && !paper.page.hasMarkedText()) else { then?(); return }
        let at = paper.cursor
        ask("rest", paper.ends, quiet: true) { [weak self] r in
            if let self, let cursor = r.cursor.map({ self.paper.now($0) }), self.paper.cursor == at { self.paper.select(from: cursor, to: cursor) }
            then?()
        }
    }
    /// To where one was in the text before a jump, or on again.
    private func goPlace(_ on: Bool) {
        paper.calm { [weak self] in
            guard let self else { return }
            self.ask("go", ["to": self.paper.head, "on": on], quiet: true) { [weak self] r in
                guard let self, let to = r.cursor else { return }
                self.window?.makeFirstResponder(self.paper.page)
                self.jump(self.paper.now(to))
            }
        }
    }
    /// Emacs looks further with the key it looks with.
    func findOn() -> Bool {
        guard finding, elsewhere, !what.isEmpty else { return false }
        goMatch(true)
        return true
    }
    func stopFinding() -> Bool {
        let was = finding
        endFind()
        return was
    }

    // ---- the text ----

    /// In a field and not in the transcript: undo is the field's own there.
    var elsewhere: Bool { ((NSApp.keyWindow ?? window)?.firstResponder as? NSTextView).map { $0 !== paper.page } ?? false }
    private func step(_ way: String) {
        if elsewhere { NSApp.sendAction(Selector(way + ":"), to: nil, from: nil); return }
        paper.calm { [weak self] in
            self?.stopFollowing()
            self?.paper.change(way) { _ in self?.timesMoved() }
        }
    }

    /// What is gone to is not selected where letters are commands.
    private func jump(_ at: Int, _ length: Int = 0) { stopFollowing(); paper.select(at, block && inText ? 0 : length) }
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
    private func goDoubt(back: Bool) {
        paper.calm { [weak self] in
            guard let self else { return }
            self.ask("doubt", ["at": self.paper.cursor.location, "back": back]) { [weak self] r in
                guard let self, let place = r.place.flatMap({ self.paper.now($0) }) else { return }
                self.window?.makeFirstResponder(self.paper.page)
                self.jump(place.location, place.length)
            }
        }
    }
    private func check(_ on: Bool) {
        paper.calm { [weak self] in
            guard let self else { return }
            self.ask("check", ["at": self.paper.cursor.location, "on": on])
            if on { self.goTurn(true) }
        }
    }
    private func firstUnchecked() {
        guard let line = paper.rows.firstIndex(where: { !$0.checked }), paper.lines.starts.indices.contains(line) else { say(t("All of it is checked.")); return }
        jump(paper.lines.starts[line])
        window?.makeFirstResponder(paper.page)
    }

    // ---- who is speaking ----

    /// The turn with the cursor, or those selected, is said by this one of the people, from 1.
    private func give(to n: Int) {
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
        say(fill("Remember the voice of {name}?", ["name": person.name]), button: t("Remember")) { [weak self] in self?.know(person.who, true) }
    }
    /// Learn somebody's voice from what they say here, or forget it.  The core says itself how the learning went.
    private func know(_ who: Int, _ on: Bool) {
        let name = self.name(of: who)
        ask("know", ["who": who, "on": on]) { [weak self] r in
            if !on, r.ok == true { self?.say(fill("The voice of {name} is forgotten.", ["name": name])) }
        }
    }

    // ---- find and replace ----

    private func showFind(replace: Bool) {
        if card == .picked { show(nil) }
        let chosen = paper.cursor
        if !elsewhere, chosen.length > 0 {
            let text = paper.storage.mutableString.substring(with: chosen)
            if !text.contains("\n") { what = text }
        }
        if wholeForNow { (whole, wholeForNow) = (false, false) }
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
        if block { paper.select(from: paper.cursor.location, to: paper.cursor.location) }
        pickSoon()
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
        if !finding { goAgain(on); return }
        // Return, pressed before the typing had paused.
        if unsought || (moment != nil && !orHere) { look(go: true); return }
        if let to = next(in: paper.matches, on, orHere) { jump(to.location, to.length) }
        showCount()
    }
    /// The first one that begins here or later, or the one before; round to the other end when there is none.
    private func next(in all: [NSRange], _ on: Bool, _ orHere: Bool = false) -> NSRange? {
        guard !all.isEmpty else { return nil }
        let at = paper.cursor.location
        var i = Paper.first(of: all, after: at)
        if i < all.count, all[i].location < at { i += 1 }
        if !on { i -= 1 } else if !orHere, i < all.count, all[i].location == at { i += 1 }
        return all[(i + all.count) % all.count]
    }
    /// What was looked for last, also when the find bar is closed.
    private func goAgain(_ on: Bool) {
        guard !what.isEmpty else { showFind(replace: false); return }
        paper.calm { [weak self] in
            guard let self else { return }
            self.ask("find", ["text": self.what, "whole": self.whole, "also": self.chosenToo]) { [weak self] r in
                guard let self, let to = self.next(in: (r.places ?? []).compactMap { self.paper.now($0) }, on) else { return }
                self.jump(to.location, to.length)
            }
        }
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
                        self?.say(fill("Saved {name}", ["name": url.lastPathComponent]), button: t("Show")) { NSWorkspace.shared.activateFileViewerSelecting([url]) }
                    }
                }
            }
        }
    }
    private func quote() {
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
    private func earlier() {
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
    func sheetGone() {
        let next = afterSheet
        afterSheet = {}
        DispatchQueue.main.async { next() }
    }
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

    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        if let id = item.representedObject as? String {
            if id == "play" { item.title = t(player.playing ? "Stop (Tab)" : "Play (Tab)") }
            if let n = Commands.speaker(id) {
                let people = state?.people ?? []
                item.title = people.indices.contains(n - 1) ? people[n - 1].name : fill("Speaker {n}", ["n": String(n)])
            }
            return can(id)
        }
        if item.action == #selector(findNext(_:)) || item.action == #selector(findBefore(_:)) { return isOpen && !broken }
        if item.action == #selector(backToSound(_:)) { return isAway }
        return isOpen && !broken
    }
    func validateToolbarItem(_ item: NSToolbarItem) -> Bool { can(item.itemIdentifier.rawValue) }

    /// The buttons of the title bar, by the names of what they do.
    private static let buttons = ["open": "folder", "undo": "arrow.uturn.backward", "redo": "arrow.uturn.forward", "find": "magnifyingglass", "export": "square.and.arrow.up", "doubt": ""]
    /// The count of doubtful words stands beside Find while there are any, and there is room.
    private func showDoubtful() {
        guard let window, let bar = window.toolbar else { return }
        let n = state?.doubtful ?? 0, wanted = n > 0 && window.frame.width >= 640, at = bar.items.firstIndex { $0.itemIdentifier.rawValue == "doubt" }
        if wanted, at == nil, let find = bar.items.firstIndex(where: { $0.itemIdentifier.rawValue == "find" }) { bar.insertItem(withItemIdentifier: NSToolbarItem.Identifier("doubt"), at: find) }
        if !wanted, let at { bar.removeItem(at: at) }
        let title = fill("{n} doubtful", ["n": String(n)])
        if let item = bar.items.first(where: { $0.itemIdentifier.rawValue == "doubt" }), item.title != title { item.title = title }
    }
    /// What Ravn is doing stands before the buttons.  Under the title, where a window has room for it, it was not drawn.
    private func showDoing() {
        guard let bar = window?.toolbar else { return }
        let name = NSToolbarItem.Identifier("doing"), at = bar.items.firstIndex { $0.itemIdentifier == name }
        if doing.isEmpty { if let at { bar.removeItem(at: at) }; return }
        if at == nil { bar.insertItem(withItemIdentifier: name, at: 0) }
        if let label = bar.items.first(where: { $0.itemIdentifier == name })?.view as? NSTextField, label.stringValue != doing { label.stringValue = doing }
    }
    func windowDidResize(_ notification: Notification) { showDoubtful() }
    /// The keys are others: the tips say so.
    func keysChanged() { for item in window?.toolbar?.items ?? [] where Session.buttons[item.itemIdentifier.rawValue] != nil { item.toolTip = Commands.shared.tip(item.itemIdentifier.rawValue) } }
    func makeToolbar() -> NSToolbar {
        let bar = NSToolbar(identifier: "no.michelli.Ravn.transcript")
        bar.delegate = self
        bar.displayMode = .iconOnly
        return bar
    }
    func toolbarDefaultItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] {
        [NSToolbarItem.Identifier("open"), NSToolbarItem.Identifier("undo"), NSToolbarItem.Identifier("redo"), .flexibleSpace, NSToolbarItem.Identifier("find"), NSToolbarItem.Identifier("export")]
    }
    func toolbarAllowedItemIdentifiers(_ toolbar: NSToolbar) -> [NSToolbarItem.Identifier] { toolbarDefaultItemIdentifiers(toolbar) + [NSToolbarItem.Identifier("doubt"), NSToolbarItem.Identifier("doing")] }
    func toolbar(_ toolbar: NSToolbar, itemForItemIdentifier itemIdentifier: NSToolbarItem.Identifier, willBeInsertedIntoToolbar flag: Bool) -> NSToolbarItem? {
        let id = itemIdentifier.rawValue
        if id == "doing" {
            let item = NSToolbarItem(itemIdentifier: itemIdentifier), label = NSTextField(labelWithString: doing)
            label.textColor = .secondaryLabelColor
            item.view = label
            // The first to go when there is little room.
            item.visibilityPriority = .low
            return item
        }
        guard let icon = Session.buttons[id] else { return nil }
        let item = NSToolbarItem(itemIdentifier: itemIdentifier)
        item.label = Commands.title(id)
        item.toolTip = Commands.shared.tip(id)
        if icon.isEmpty { item.title = fill("{n} doubtful", ["n": String(state?.doubtful ?? 0)]) } else { item.image = NSImage(systemSymbolName: icon, accessibilityDescription: Commands.title(id)) }
        item.isBordered = true
        item.action = #selector(command(_:))
        return item
    }
}
