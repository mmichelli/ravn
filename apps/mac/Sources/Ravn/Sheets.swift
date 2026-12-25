import SwiftUI

/// What a new recording needs to be asked about: the language, and how many people there are.  Without a
/// path the text is there already, and only the language is asked, to find the times.
struct AskView: View {
    let session: Session
    let path: String?
    let ask: Ask
    @Environment(\.dismiss) private var dismiss
    @State private var language: Int
    @State private var people = 0

    init(session: Session, path: String?, ask: Ask) {
        self.session = session
        self.path = path
        self.ask = ask
        // As last time; the first time, as the app speaks.
        let before = session.languages.firstIndex { $0.codes == ask.languages }
        let guess = session.languages.firstIndex { $0.codes == [Words.language == "nb" ? "no" : "en"] }
        _language = State(initialValue: (ask.languages.isEmpty ? guess : before) ?? 0)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
            VStack(alignment: .leading, spacing: 4) {
                Text(t("What is spoken here?")).font(Theme.title).accessibilityAddTraits(.isHeader)
                Text(ask.name).foregroundStyle(Theme.muted).lineLimit(2).truncationMode(.middle)
            }
            Form {
                Picker(t("Language"), selection: $language) { ForEach(session.languages.indices, id: \.self) { Text(session.languages[$0].name).tag($0) } }
                if path != nil {
                    Picker(t("People speaking"), selection: $people) { ForEach(0..<7, id: \.self) { Text($0 == 0 ? t("Find out") : String($0)).tag($0) } }
                }
            }
            HStack {
                Spacer()
                Button(t("Cancel")) { dismiss() }.keyboardShortcut(.cancelAction)
                Button(t(path == nil ? "Find the times" : "Write it down")) {
                    let codes = session.languages.indices.contains(language) ? session.languages[language].codes : []
                    dismiss()
                    if let path { session.begin(path, codes, people) } else { session.fit(codes) }
                }.mainButton().keyboardShortcut(.defaultAction)
            }
        }.padding(24).frame(width: 420)
    }
}

/// A row in a list to choose from.
private struct Choice: View {
    let name: String
    let about: String
    var end = ""
    let press: () -> Void
    @State private var over = false
    @Environment(\.isEnabled) private var can
    var body: some View {
        Button(action: press) {
            HStack {
                VStack(alignment: .leading, spacing: 4) {
                    Text(name).fontWeight(.semibold)
                    Text(about).foregroundStyle(Theme.muted)
                }
                Spacer()
                Text(end).foregroundStyle(Theme.muted)
            }.padding(.horizontal, 12).padding(.vertical, 8).contentShape(Rectangle())
                .background(RoundedRectangle(cornerRadius: 8).fill(over && can ? Theme.accent.opacity(0.13) : Color.clear))
        }.buttonStyle(.plain).opacity(can ? 1 : 0.5).onHover { over = $0 }
    }
}

struct ExportView: View {
    let session: Session
    @Environment(\.dismiss) private var dismiss
    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(t("Where is the text going?")).font(Theme.title).accessibilityAddTraits(.isHeader)
            VStack(spacing: 0) {
                ForEach(session.exports) { to in
                    let cannot = to.needs_times && session.untimed
                    Choice(name: to.name, about: cannot ? t("Needs the time of each word") : to.about, end: "." + to.extension) { session.save(as: to) }.disabled(cannot)
                }
            }.padding(4).background(RoundedRectangle(cornerRadius: 12).fill(Theme.raised))
            HStack { Spacer(); Button(t("Cancel")) { dismiss() }.keyboardShortcut(.cancelAction) }
        }.padding(24).frame(width: 480)
    }
}

/// The transcript as it was at another time: opened beside this one, which stays as it is.
struct VersionsView: View {
    let session: Session
    let all: [Version]
    @Environment(\.dismiss) private var dismiss
    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text(t("Earlier versions")).font(Theme.title).accessibilityAddTraits(.isHeader)
            ScrollView {
                VStack(spacing: 0) {
                    ForEach(all) { v in
                        Choice(name: Date(timeIntervalSince1970: v.when).formatted(date: .abbreviated, time: .shortened), about: t("Opens as a file of its own")) { session.restore(v) }
                    }
                }
            }.frame(maxHeight: 380).background(RoundedRectangle(cornerRadius: 12).fill(Theme.raised))
            HStack { Spacer(); Button(t("Cancel")) { dismiss() }.keyboardShortcut(.cancelAction) }
        }.padding(24).frame(width: 440)
    }
}

/// Asked in the margin: who says this turn, what they are called everywhere, and whether to know their voice.
struct WhoView: View {
    let people: [Person]
    let now: Int?
    let give: (Int) -> Void
    let somebody: (String) -> Void
    let rename: (String) -> Void
    let know: (Bool) -> Void
    @State private var other = ""
    @State private var name: String
    @FocusState private var naming: Bool

    init(people: [Person], now: Int?, give: @escaping (Int) -> Void, somebody: @escaping (String) -> Void, rename: @escaping (String) -> Void, know: @escaping (Bool) -> Void) {
        self.people = people
        self.now = now
        self.give = give
        self.somebody = somebody
        self.rename = rename
        self.know = know
        _name = State(initialValue: people.first { $0.who == now }?.name ?? "")
    }
    /// Whether the voice of the one who speaks is known; nil when nobody does, or they have no name.
    private var known: Bool? { people.first { $0.who == now }?.known }
    private func blank(_ text: String) -> Bool { text.trimmingCharacters(in: .whitespaces).isEmpty }

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text(t("Who says this?")).fontWeight(.semibold)
            ForEach(Array(people.enumerated()), id: \.element.id) { n, person in
                Button { give(person.who) } label: {
                    HStack(spacing: 8) {
                        Image(systemName: "checkmark").opacity(person.who == now ? 1 : 0).accessibilityHidden(true)
                        Text(person.name).foregroundStyle(Color(nsColor: Theme.person(person.who))).fontWeight(.semibold).lineLimit(1)
                        Spacer()
                        if n < 9 { Text("⌘\(n + 1)").foregroundStyle(Theme.muted) }
                    }.padding(.vertical, 4).contentShape(Rectangle())
                }.buttonStyle(.plain).accessibilityAddTraits(person.who == now ? .isSelected : [])
            }
            TextField(t("Somebody else"), text: $other).onSubmit { if !blank(other) { somebody(other) } }
            if now != nil {
                Divider().padding(.vertical, 4)
                Text(t("Name, everywhere")).fontWeight(.semibold)
                TextField(t("Name, everywhere"), text: $name).focused($naming).onSubmit { if !blank(name) { rename(name) } }
                // Only for somebody with a name, and off until the user wants it: a voice points out a person.
                if let known {
                    Toggle(isOn: Binding(get: { known }, set: { know($0) })) { Text(t("Know this voice next time")).frame(maxWidth: .infinity, alignment: .leading) }
                        .toggleStyle(.switch).controlSize(.small).padding(.top, 4)
                        .help(t("Ravn keeps numbers that say what the voice is like, on this computer only. Ask the person first."))
                }
            }
        }
        .textFieldStyle(.roundedBorder).font(Theme.small).padding(16).frame(width: 280)
        // The name is what one comes here for, as long as it is only a number.
        .onAppear { if now != nil, known == nil { DispatchQueue.main.async { naming = true } } }
    }
}

/// Every key, in a window of its own that can stay open beside the text.
struct KeysView: View {
    private static let all: [(String, String)] = [
        ("Play and stop", "Tab, ⌥⌘P"), ("Play from the cursor", "⌘J"), ("Play from a word", "⌘-click"), ("Five seconds back, or on", "⌥⌘← →"), ("Slower, or faster", "⌃⌘− +"),
        ("The turn before, or after", "⌘↑ ↓"), ("Give this to speaker 1 to 9", "⌘1 … 9"), ("Who says this?", "⌘K"), ("Split a turn, or join two", "Return, Backspace"),
        ("The next doubtful word", "F8, ⌘D"), ("Checked to here", "⌘Return"), ("The first turn that is not checked", "F7"),
        ("Find", "⌘F"), ("The next match, or the one before", "⌘G, ⇧⌘G"), ("Find and replace", "⌥⌘F"), ("Undo, or redo", "⌘Z, ⇧⌘Z"), ("Copy with name and time", "⇧⌘C"), ("Export", "⌘E"), ("Import a transcript", "⇧⌘O"),
    ]
    var body: some View {
        ScrollView {
            VStack(spacing: 0) {
                ForEach(Array(KeysView.all.enumerated()), id: \.offset) { _, row in
                    HStack { Text(t(row.0)); Spacer(); Text(t(row.1)).foregroundStyle(Theme.muted) }.padding(.vertical, 8).accessibilityElement(children: .combine)
                    Divider()
                }
            }.padding(24)
        }.font(Theme.small).background(Theme.ground).frame(width: 440, height: 560)
    }
}

struct SettingsView: View {
    @ObservedObject private var look = Look.shared
    /// Asks a core of the settings' own, which keeps what was chosen.
    private let ask: (String, [String: Any], @escaping (Reply) -> Void) -> Void
    /// The people whose voices are known, once the core has said who they are.
    @State private var voices: [String] = []
    @State private var wrong = ""
    init(ask: @escaping (String, [String: Any], @escaping (Reply) -> Void) -> Void) { self.ask = ask }
    private func keep(_ chosen: [String: Any]) { ask("settings", chosen) { _ in } }
    @MainActor private func askVoices(forget name: String? = nil) {
        var args: [String: Any] = [:]
        if let name { args["forget"] = name }
        ask("voices", args) { r in
            if let all = r.voices { voices = all }
            wrong = r.error ?? ""
            if name != nil { Delegate.shared.voicesChanged() }
        }
    }

    var body: some View {
        Form {
            Section(t("Playing")) {
                Stepper(value: Binding(get: { look.stepBack }, set: { look.stepBack = $0; keep(["step_back": $0]) }), in: 0...10, step: 0.5) {
                    VStack(alignment: .leading) {
                        HStack { Text(t("Step back when stopped")); Spacer(); Text(look.stepBack.formatted()).monospacedDigit() }
                        Text(t("In seconds. It starts again a little before where you stopped.")).foregroundStyle(Theme.muted)
                    }
                }
            }
            Section(t("Voices Ravn knows")) {
                Text(t(voices.isEmpty ? "Nobody. To know somebody again in later recordings, click their name in a transcript." : "They get their names by themselves in new recordings. What is kept is numbers, not sound, and only on this computer.")).foregroundStyle(Theme.muted)
                // The window is as high as what is in it, but not higher than the screen.
                if voices.count > 6 { ScrollView { VStack(spacing: 8) { known } }.frame(height: 200) } else { known }
                if !wrong.isEmpty { Text(wrong) }
            }
            Section(t("Colours")) {
                Toggle(isOn: Binding(get: { look.computer }, set: { look.computer = $0; keep(["computer_colours": $0]) })) {
                    Text(t("The computer's colours"))
                    Text(t("In place of Ravn's own.")).foregroundStyle(Theme.muted)
                }
            }
            Section(t("Where things are")) {
                Text(t("Transcripts are saved beside their recordings. When you delete one, delete its earlier versions here too.")).foregroundStyle(Theme.muted)
                if let folders = look.folders {
                    folder("Earlier versions", folders.versions)
                    folder("Speech models", folders.models)
                }
            }
        }.formStyle(.grouped).scrollContentBackground(.hidden).font(Theme.small).tint(Theme.accent).background(Theme.ground).frame(width: 520).fixedSize(horizontal: false, vertical: true)
            // Somebody may have become known in a window since.
            .onAppear { askVoices() }
            .onReceive(NotificationCenter.default.publisher(for: NSWindow.didBecomeKeyNotification)) { _ in askVoices() }
    }
    @MainActor private var known: some View {
        ForEach(voices, id: \.self) { name in
            HStack {
                Text(name).lineLimit(1)
                Spacer()
                Button(t("Forget")) { askVoices(forget: name) }.accessibilityLabel(t("Forget") + " " + name)
            }
        }
    }
    private func folder(_ name: String, _ path: String) -> some View {
        HStack {
            VStack(alignment: .leading) { Text(t(name)); Text(path).foregroundStyle(Theme.muted).lineLimit(1).truncationMode(.middle) }
            Spacer()
            IconButton(icon: "folder", tip: "Show in the Finder") {
                try? FileManager.default.createDirectory(atPath: path, withIntermediateDirectories: true)
                NSWorkspace.shared.open(URL(fileURLWithPath: path))
            }
        }
    }
}
