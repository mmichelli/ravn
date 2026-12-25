// The Mac app draws what the shared Rust core tells it.  The core runs as a helper process inside
// the app bundle, one for each window, and is spoken to over its standard input and output, one
// JSON object per line.  What can be said is written at the top of crates/service/src/main.rs.
import Foundation

struct Change: Decodable { let at: Int; let removed: Int; let text: String; let cursor: Int? }
/// What stands in the margin beside a line, and the places in the line the model was unsure of.
struct Row: Decodable { let name: String; let who: Int?; let time: String; let start: Double; let checked: Bool; var doubts: [[Int]]
    var looks: [Style]
    /// Where the subtitle stands on the picture, as on a keypad; 0 is the usual place.
    let spot: Int }
/// How some letters of a line look: [0, 9, "bold"].
struct Style: Decodable {
    var at: Int, length: Int
    let name: String
    init(from decoder: Decoder) throws {
        var all = try decoder.unkeyedContainer()
        at = try all.decode(Int.self)
        length = try all.decode(Int.self)
        name = try all.decode(String.self)
    }
}
/// How the whole text is set: "plain", "serif" or "typewriter"; the size; and hundredths of it from line to line.
struct Dress: Decodable, Equatable { var font = "plain", size = 17, apart = 145 }
/// What the keys of Vim and Emacs, and the commands that only edit, come to.  To be done in order.
enum Deed: Decodable {
    /// The other end of what is selected, and the cursor.
    case select(Int, Int)
    case change(Change), copy(String), run(String), middle
    /// Whether it goes after the cursor, and how many times.
    case paste(Bool, Int)
    /// How many down, or up, and whether what is on the way is selected.
    case rows(Int, Bool), halves(Int, Bool)
    /// Whether to the next one or the one before.
    case find(String, Bool)
    init(from decoder: Decoder) throws {
        var all = try decoder.unkeyedContainer()
        switch try all.decode(String.self) {
        case "select":
            let from = try all.decode(Int.self), to = try all.decode(Int.self)
            self = .select(from, to)
        case "change": self = .change(try all.decode(Change.self))
        case "copy": self = .copy(try all.decode(String.self))
        case "run": self = .run(try all.decode(String.self))
        case "middle": self = .middle
        case "paste":
            let after = try all.decode(Bool.self), count = try all.decode(Int.self)
            self = .paste(after, count)
        case "rows":
            let n = try all.decode(Int.self), on = try all.decode(Bool.self)
            self = .rows(n, on)
        case "halves":
            let n = try all.decode(Int.self), on = try all.decode(Bool.self)
            self = .halves(n, on)
        case "find":
            let text = try all.decode(String.self), on = try all.decode(Bool.self)
            self = .find(text, on)
        default: throw DecodingError.dataCorruptedError(in: all, debugDescription: "not known")
        }
    }
}
/// What is on the picture now, and until when.
struct Subtitle: Decodable, Equatable { let lines: String; var spot: Int; let until: Double }
/// An action that was found, what it is called, and its key.
struct Found: Decodable, Identifiable { let id: String; let name: String; let key: String }
struct Rows: Decodable { let from: Int; let removed: Int; let rows: [Row] }
/// `does` is what the button asks for: "listen", "fit", or "recording".
struct Banner: Decodable, Equatable { let text: String; let button: String?; let does: String? }
/// Somebody who speaks: `who` is their number in the core.  Whether their voice is known; nil as long as they are only "Speaker 2".
struct Person: Identifiable { let who: Int; let name: String; let known: Bool?; var id: Int { who } }
/// The rest of the window, whole each time.
struct Shown: Decodable, Equatable {
    let title: String; let path: String; let recording: String?; let duration: Double; let speakers: [String?]; let known: [Bool?]; let note: String
    let progress: Double?; let banner: Banner?; let undo: Bool; let redo: Bool; let doubtful: Int; let unsaved: Bool
    /// The moments the text is tied to, how it is set, and why its times cannot be moved.
    let pins: [Double]; let dress: Dress; let not_timed: String?
    /// Those there are, as they are listed and as ⌘1 to ⌘9 count them.  A null has become one with somebody else.
    var people: [Person] { speakers.enumerated().compactMap { who, name in name.map { Person(who: who, name: $0, known: known.indices.contains(who) ? known[who] : nil) } } }
}
struct Chosen: Decodable { let computer_colours: Bool; let step_back: Double; let speed: Double; let click_goes: Bool; let video: Bool; let subtitles: Bool }
struct Recent: Decodable, Identifiable { let path: String; let name: String; let folder: String?; var id: String { path } }
struct Export: Decodable, Identifiable { let to: String; let name: String; let about: String; let `extension`: String; let needs_times: Bool; var id: String { to } }
/// Where the core keeps what the user may want to look at, or delete.
struct Folders: Decodable, Equatable { let models: String; let versions: String }
struct Language: Decodable { let name: String; let codes: [String] }
struct Ask: Decodable { let name: String; let languages: [String] }
struct Opened: Decodable { let text: String; let cursor: Int; let time: Double; let speed: Double }
struct Download: Decodable { let size: String }
struct Version: Decodable, Identifiable { let when: Double; let path: String; var id: String { path } }

/// Another way the text spells a word, and how many times: ["Isachsen", 2].
struct Also: Decodable {
    let word: String; let count: Int
    init(from decoder: Decoder) throws {
        var both = try decoder.unkeyedContainer()
        word = try both.decode(String.self)
        count = try both.decode(Int.self)
    }
}

/// An answer, or something said without being asked.
struct Reply: Decodable {
    var id: Int?; var ok: Bool?; var error: String?; var event: String?
    var change: Change?; var rows: Rows?; var state: Shown?; var toast: String?
    var words: [String: String]?; var language: String?; var settings: Chosen?; var recent: [Recent]?; var exports: [Export]?; var media: [String]?; var imports: [String]?; var folders: Folders?; var languages: [Language]?
    var ask: Ask?; var opened: Opened?; var download: Download?
    var places: [[Int]]?; var place: [Int]?; var also: [Also]?; var count: Int?; var time: Double?; var times: [Double]?; var voices: [String]?; var text: String?; var versions: [Version]?; var path: String?
    var subtitle: Subtitle?; var actions: [Found]?; var keys: [[String]]?; var shown: [String: String]?
    /// Of the keys: whether it was one of Vim's, what to do, where the cursor belongs, whether it covers a letter, whether another key is waited for, and whether Emacs' mark is set.
    var taken: Bool?; var `do`: [Deed]?; var cursor: Int?; var block: Bool?; var waits: Bool?; var mark: Bool?
    var sets: [[String]]?; var chosen: String?
    /// Of the waves: which letter these begin at, and whether it is all.
    var from: Int?; var heights: String?; var done: Bool?
    /// Whether the text is another now.
    var edits: Bool { change != nil || (`do` ?? []).contains { (deed: Deed) -> Bool in if case .change = deed { return true } else { return false } } }
}

/// The words the app says.  The English text is the key; the core has the others.
enum Words {
    static var all: [String: String] = [:]
    static var language = "en"
}
func t(_ text: String) -> String { Words.all[text] ?? text }
/// With each `{name}` in it replaced by its value.
func fill(_ text: String, _ with: [String: String]) -> String {
    var out = t(text)
    for (name, value) in with { out = out.replacingOccurrences(of: "{\(name)}", with: value) }
    return out
}
/// A time as it is read: "3:07", or "1:02:09" from the first hour on.
func clock(_ seconds: Double) -> String {
    let s = seconds.isFinite ? Int(max(0, seconds)) : 0
    return s >= 3600 ? String(format: "%d:%02d:%02d", s / 3600, s / 60 % 60, s % 60) : String(format: "%d:%02d", s / 60, s % 60)
}

/// Where Ravn keeps its own things on a Mac.
enum Places {
    private static let env = ProcessInfo.processInfo.environment
    static let data = env["RAVN_DATA"] ?? FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].appendingPathComponent("Ravn").path
    static let engine = env["RAVN_ENGINE"] ?? ""
    static let models = env["RAVN_MODELS"] ?? ""
    static var service: URL {
        env["RAVN_SERVICE"].map { URL(fileURLWithPath: $0) }
            ?? Bundle.main.url(forAuxiliaryExecutable: "ravn-service")
            ?? Bundle.main.bundleURL.appendingPathComponent("ravn-service")
    }
}

/// Bytes in, whole lines out.
private final class Reader {
    private var part = Data()
    func take(_ data: Data) -> [Data] {
        var lines: [Data] = []
        var from = data.startIndex
        while let end = data[from...].firstIndex(of: 0x0A) {
            part.append(data[from..<end])
            lines.append(part)
            part = Data()
            from = data.index(after: end)
        }
        part.append(data[from...])
        return lines
    }
}

final class Service {
    /// Told everything that comes, in order, before the one who asked is.
    var heard: (Reply) -> Void = { _ in }
    /// It has stopped by itself.
    var died: () -> Void = {}
    private(set) var stopped = false
    private var process: Process?
    private var input: FileHandle?
    private var nextId = 1
    private var waiting: [Int: (Reply) -> Void] = [:]
    /// Written from a queue of its own: a pipe that is full makes nobody's typing wait.
    private let writing = DispatchQueue(label: "no.michelli.Ravn.service")

    init() {
        let p = Process()
        p.executableURL = Places.service
        let stdin = Pipe(), stdout = Pipe()
        p.standardInput = stdin
        p.standardOutput = stdout
        let reader = Reader()
        // Read and decoded away from the window's thread: ten hours of transcript are some megabytes.
        stdout.fileHandleForReading.readabilityHandler = { [weak self] handle in
            let data = handle.availableData
            if data.isEmpty { handle.readabilityHandler = nil; return }
            for line in reader.take(data) {
                do {
                    let reply = try JSONDecoder().decode(Reply.self, from: line)
                    DispatchQueue.main.async { self?.receive(reply) }
                } catch { NSLog("Ravn: an answer could not be read") }   // never what was in it
            }
        }
        p.terminationHandler = { [weak self] _ in DispatchQueue.main.async { self?.ended() } }
        do {
            try p.run()
            process = p
            input = stdin.fileHandleForWriting
        } catch { DispatchQueue.main.async { [weak self] in self?.ended() } }
    }

    private func receive(_ reply: Reply) {
        heard(reply)
        if let id = reply.id, let done = waiting.removeValue(forKey: id) { done(reply) }
    }

    private func ended() {
        guard !stopped else { return }
        stopped = true
        died()
        let left = waiting
        waiting = [:]
        for (_, done) in left.sorted(by: { $0.key < $1.key }) { done(Reply(ok: false)) }
    }

    /// Ask something.  Answers come in the order things were asked in.
    @discardableResult
    func send(_ cmd: String, _ args: [String: Any] = [:], then: ((Reply) -> Void)? = nil) -> Int {
        let id = nextId
        nextId += 1
        var body = args
        body["cmd"] = cmd
        body["id"] = id
        guard !stopped, let input, var data = try? JSONSerialization.data(withJSONObject: body) else {
            // Never before `send` has returned: who asks may need the number first.
            if let then { DispatchQueue.main.async { then(Reply(ok: false)) } }
            return id
        }
        data.append(0x0A)
        if let then { waiting[id] = then }
        let line = data
        writing.async { try? input.write(contentsOf: line) }
        return id
    }

    func hello(_ then: @escaping (Reply) -> Void) {
        let system = Locale.preferredLanguages.first ?? Locale.current.identifier
        send("hello", ["data_dir": Places.data, "engine": Places.engine, "models": Places.models, "system": system]) { r in
            if let words = r.words { Words.all = words }
            if let language = r.language { Words.language = language }
            if let chosen = r.settings { Look.shared.take(chosen) }
            if let folders = r.folders { Look.shared.folders = folders }
            then(r)
        }
    }

    /// No more is asked: the core saves what is left, if anything is, and ends.
    func end() {
        stopped = true
        waiting = [:]
        let input = self.input
        writing.async { try? input?.close() }
    }
}
