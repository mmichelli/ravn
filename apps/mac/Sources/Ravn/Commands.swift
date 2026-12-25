// Everything Ravn can be asked to do, and the keys that ask for it.  Both are the core's (crates/core/src/keys.rs): which
// key does what comes from "keymap", with the user's own, and what is found by typing from "actions".
import AppKit
import SwiftUI

@MainActor final class Commands: ObservableObject {
    static let shared = Commands()
    /// The names by which the core knows them, and what they are called in the menus.  try-service.py sees that they are the core's.
    static let titles: [(id: String, title: String)] = [
        ("palette", "Show all commands"), ("open", "Open a recording or a transcript"), ("import", "Import a transcript…"), ("export", "Export"),
        ("play", "Play and stop"), ("play-here", "Play from the cursor"), ("back", "Back 5 seconds"), ("on", "Forward 5 seconds"), ("slower", "Slower"), ("faster", "Faster"),
        ("undo", "Undo"), ("redo", "Redo"), ("find", "Find"), ("find-next", "Next match"), ("find-back", "Previous match"), ("replace", "Find and replace"), ("place-back", "Go back"), ("place-on", "Go forward"),
        ("doubt", "Next doubtful word"), ("doubt-back", "Previous doubtful word"),
        ("checked", "Checked to here"), ("unchecked", "Uncheck from here"), ("go-on", "First unchecked turn"), ("quote", "Copy as a quote"),
        ("bold", "Bold"), ("italic", "Italic"), ("underline", "Underline"), ("mark-yellow", "Highlight yellow"), ("mark-green", "Highlight green"), ("mark-blue", "Highlight blue"), ("plain", "Clear formatting"),
        ("style", "Text style"), ("larger", "Larger text"), ("smaller", "Smaller text"), ("usual-size", "Reset text size"),
        ("timing", "Timing"), ("fit", "Find the time of each word"), ("another", "Change recording…"), ("video", "Show or hide the video"), ("subtitles", "Show or hide subtitles"),
        ("subtitle-up", "Move subtitle up"), ("subtitle-down", "Move subtitle down"), ("subtitle-left", "Move subtitle left"), ("subtitle-right", "Move subtitle right"), ("earlier", "Earlier versions"),
        ("speaker-1", "Change to speaker 1"), ("speaker-2", "Change to speaker 2"), ("speaker-3", "Change to speaker 3"), ("speaker-4", "Change to speaker 4"), ("speaker-5", "Change to speaker 5"),
        ("speaker-6", "Change to speaker 6"), ("speaker-7", "Change to speaker 7"), ("speaker-8", "Change to speaker 8"), ("speaker-9", "Change to speaker 9"),
        ("settings", "Settings"), ("keys", "Keyboard shortcuts"), ("keys-vscode", "VS Code keys"), ("keys-vim", "Vim keys"), ("keys-emacs", "Emacs keys"), ("keymap", "Edit shortcuts"), ("about", "About Ravn"), ("close", "Close the window"),
    ]
    /// Those that need no transcript.
    static let ofTheApp: Set<String> = ["palette", "open", "import", "settings", "keys", "keys-vscode", "keys-vim", "keys-emacs", "keymap", "about", "close"]
    private static let actions = Set(titles.map { $0.id })
    static func title(_ id: String) -> String { t(titles.first { $0.id == id }?.title ?? id) }
    /// The number, from 1, of the speaker a command gives the text to.
    static func speaker(_ id: String) -> Int? { id.hasPrefix("speaker-") ? Int(id.dropFirst(8)) : nil }

    /// The key of each as it is shown; empty when it has none.
    @Published private(set) var shown: [String: String] = [:]
    /// Whose keys the text can be edited with, as [["vim", "Vim"]…], and whose it is.
    @Published private(set) var sets: [[String]] = []
    @Published private(set) var chosen = "vscode"
    /// As the core names them: "shift+cmd+p", or two in a row with a space between.  An action's own first one comes last.
    private var keys: [(key: String, id: String)] = [], said: [[String]] = []
    private var file = Places.data + "/keymap.json"
    private var stamp: Date?
    /// The first of two keys has been pressed.
    private var first: String?

    func tip(_ id: String) -> String {
        let name = Commands.title(id), key = shown[id] ?? ""
        return key.isEmpty ? name : "\(name) (\(key))"
    }

    // ---- the file ----

    private func changed() -> Date? { (try? FileManager.default.attributesOfItem(atPath: file))?[.modificationDate] as? Date }
    /// What a core says about the keys.  Each window asks its own, which has to know them too.
    func take(_ r: Reply) {
        guard let all = r.keys else { return }
        if let path = r.path { file = path }
        stamp = changed()
        let shown = r.shown ?? [:], chosen = r.chosen ?? self.chosen
        if all == said && shown == self.shown && chosen == self.chosen { return }
        said = all
        keys = all.compactMap { (both: [String]) -> (key: String, id: String)? in both.count == 2 ? (key: both[0], id: both[1]) : nil }
        (self.shown, self.chosen, sets) = (shown, chosen, r.sets ?? [])
        first = nil
        Delegate.shared.keysChanged()
    }
    /// Whether they have to be read again: the file has been saved.
    var old: Bool { keys.isEmpty || changed() != stamp }

    // ---- keys pressed ----

    private static let named: [UInt16: String] = [36: "enter", 76: "enter", 49: "space", 48: "tab", 53: "escape", 51: "backspace", 117: "delete", 126: "up", 125: "down", 123: "left", 124: "right",
        115: "home", 119: "end", 116: "pageup", 121: "pagedown", 122: "f1", 120: "f2", 99: "f3", 118: "f4", 96: "f5", 97: "f6", 98: "f7", 100: "f8", 101: "f9", 109: "f10", 103: "f11", 111: "f12"]

    /// The key that was pressed, named as the core does: by what it types without Shift, and by what it typed.
    private func names(_ event: NSEvent) -> [String] {
        let held = event.modifierFlags, shift = held.contains(.shift)
        let with = { (shift: Bool, name: String) -> String in
            var key = ""
            if held.contains(.control) { key += "ctrl+" }
            if held.contains(.option) { key += "alt+" }
            if shift { key += "shift+" }
            if held.contains(.command) { key += "cmd+" }
            return key + name
        }
        if let name = Commands.named[event.keyCode] { return [with(shift, name)] }
        var plain = event.characters(byApplyingModifiers: [])?.lowercased() ?? ""
        // An accent that waits for a letter writes nothing yet.
        if plain.isEmpty { plain = event.charactersIgnoringModifiers?.lowercased() ?? "" }
        if plain.isEmpty { return [] }
        // "+" and "?" are on Shift on some keyboards and not on others.
        guard shift, let typed = event.characters(byApplyingModifiers: .shift), let sign = typed.first, !sign.isLetter else { return [with(shift, plain)] }
        return [with(true, plain), with(false, typed)]
    }

    /// Do what a key asks for.  False: it goes where it would have gone.
    func press(_ event: NSEvent) -> Bool {
        // A dialog, a list that is open and what is being composed have their keys to themselves.
        guard let session = NSApp.keyWindow?.delegate as? Session, session.window?.attachedSheet == nil, !session.paper.page.hasMarkedText() else { first = nil; return false }
        return session.press(event)
    }

    /// The key as the core is to be asked about it, what it writes, and whether to ask also while text is typed.  Nil: it is not for Vim, or Emacs' mark.
    func forHands(_ event: NSEvent) -> (key: String, typed: String, always: Bool)? {
        let names = self.names(event)
        guard chosen != "vscode", first == nil, let key = names.first else { return nil }
        let vim = chosen == "vim", held = event.modifierFlags, name = Commands.named[event.keyCode], always = vim && (held.contains(.control) || name == "escape")
        if !held.intersection([.command, .control]).isEmpty { return (key, "", always) }
        if let name { return (key, name == "space" ? " " : "", always) }
        var typed = event.characters ?? ""
        if !vim {
            // What Option writes is typed too, unless the key does something.  An accent that waits for a letter is the text's to compose.
            if held.contains(.option), keys.contains(where: { one in names.contains { one.key == $0 || one.key.hasPrefix($0 + " ") } }) { return (key, "", false) }
            return (held.contains(.option) && !typed.isEmpty ? typed : key, typed, false)
        }
        if typed.isEmpty { typed = event.charactersIgnoringModifiers ?? "" }
        // A sign is itself, on whatever key a keyboard has it: "[" and "$" are on Option on many.  The letters there are nothing to Vim.
        if typed.unicodeScalars.count == 1, typed.unicodeScalars.allSatisfy({ $0.isASCII && $0.value > 32 && !$0.properties.isAlphabetic }) { return (typed, typed, always) }
        return (key, held.contains(.option) ? "" : typed, always)
    }
    /// Where letters are commands, only keys that move or do something else go on to the text: none that writes or deletes.
    func harmless(_ event: NSEvent) -> Bool {
        if event.modifierFlags.contains(.command) { return true }
        guard let name = Commands.named[event.keyCode] else { return false }
        return !["enter", "space", "backspace", "delete"].contains(name)
    }

    /// Do what the keymap has a key for.
    func handle(_ event: NSEvent, in session: Session) -> Bool {
        let names = self.names(event)
        if let one = first {
            first = nil
            if let two = keys.first(where: { both in names.contains { both.key == "\(one) \($0)" } }) { _ = run(two.id, in: session) }
            return true
        }
        // In a field, Option writes signs and moves by words.
        if session.elsewhere, Commands.named[event.keyCode]?.hasPrefix("f") != true, event.modifierFlags.intersection([.command, .control]).isEmpty { return false }
        for name in names {
            if let one = keys.first(where: { $0.key == name }) {
                if run(one.id, in: session) { return true }
                continue
            }
            if keys.contains(where: { $0.key.hasPrefix(name + " ") }) { first = name; return true }
        }
        return false
    }
    private func run(_ id: String, in session: Session) -> Bool {
        guard Commands.actions.contains(id) else {
            // These are for the text; a field has its own.
            if session.inText { session.hand(id); return true }
            return id == "cancel" && session.stopFinding()
        }
        // Emacs looks further with the key it looks with.
        if id == "find", chosen == "emacs", session.findOn() { return true }
        guard session.can(id) else { return false }
        session.run(id)
        return true
    }

    // ---- keys in the menus ----

    private static let signs: [String: Int] = ["up": NSUpArrowFunctionKey, "down": NSDownArrowFunctionKey, "left": NSLeftArrowFunctionKey, "right": NSRightArrowFunctionKey, "home": NSHomeFunctionKey, "end": NSEndFunctionKey,
        "pageup": NSPageUpFunctionKey, "pagedown": NSPageDownFunctionKey, "f1": NSF1FunctionKey, "f2": NSF2FunctionKey, "f3": NSF3FunctionKey, "f4": NSF4FunctionKey, "f5": NSF5FunctionKey, "f6": NSF6FunctionKey,
        "f7": NSF7FunctionKey, "f8": NSF8FunctionKey, "f9": NSF9FunctionKey, "f10": NSF10FunctionKey, "f11": NSF11FunctionKey, "f12": NSF12FunctionKey,
        "enter": 13, "space": 32, "tab": 9, "escape": 27, "backspace": 8, "delete": NSDeleteFunctionKey]
    /// Have a menu item show a key, and answer to it.
    private func show(_ key: String, on item: NSMenuItem) {
        // The sign "+" is a key too: "cmd++".
        let plus = key.hasSuffix("++"), parts = (plus ? String(key.dropLast(2)) : key).split(separator: "+").map(String.init)
        let name = plus ? "+" : parts.last ?? "", held = plus ? parts : Array(parts.dropLast())
        var mask: NSEvent.ModifierFlags = []
        for h in held {
            switch h {
            case "ctrl": mask.insert(.control)
            case "alt": mask.insert(.option)
            case "shift": mask.insert(.shift)
            case "cmd": mask.insert(.command)
            default: break
            }
        }
        if let code = Commands.signs[name], let sign = UnicodeScalar(UInt32(code)) { item.keyEquivalent = String(Character(sign)) } else { item.keyEquivalent = name }
        item.keyEquivalentModifierMask = mask
    }
    /// A menu item for a command.  Without a target it goes to the window in front, which says whether it can be done.
    static func item(_ id: String, _ title: String? = nil) -> NSMenuItem {
        let item = NSMenuItem(title: title.map { t($0) } ?? Commands.title(id), action: #selector(Session.command(_:)), keyEquivalent: "")
        item.representedObject = id
        return item
    }
    /// The key a command has, if it is only one.
    func show(for id: String, on item: NSMenuItem) { if let one = keys.last(where: { $0.id == id }), !one.key.contains(" ") { show(one.key, on: item) } }
    /// A key of the Mac's own, unless a command has it.
    func show(own key: String, on item: NSMenuItem) { if !keys.contains(where: { $0.key == key || $0.key.hasPrefix(key + " ") }) { show(key, on: item) } }
}

/// Everything that can be done now, found by typing.
struct PaletteView: View {
    let session: Session
    @Environment(\.dismiss) private var dismiss
    @State private var typed = ""
    @State private var found: [Found] = []
    @State private var at = 0
    /// Counts the questions, so that only the last answer is shown.
    @State private var asked = 0
    @FocusState private var focused: Bool

    init(session: Session) { self.session = session }

    @MainActor private func look() {
        asked += 1
        let mine = asked
        session.actions(typed) { all in if mine == asked { found = all; at = 0 } }
    }
    @MainActor private func pick(_ one: Found) {
        // Once the list is gone, so that what is asked for has the window to itself.
        session.afterSheet = { [weak session] in session?.run(one.id) }
        dismiss()
    }

    var body: some View {
        VStack(spacing: 8) {
            TextField(t("Search commands"), text: $typed).textFieldStyle(.plain).font(Theme.reading).focused($focused).padding(12)
                .onSubmit { if found.indices.contains(at) { pick(found[at]) } }
                .onKeyPress(.downArrow) { at = min(at + 1, max(found.count - 1, 0)); return .handled }
                .onKeyPress(.upArrow) { at = max(at - 1, 0); return .handled }
            ScrollViewReader { list in
                ScrollView {
                    LazyVStack(spacing: 0) {
                        if found.isEmpty, asked > 0 { Text(t("No matches")).foregroundStyle(Theme.muted).padding(.top, 24) }
                        ForEach(Array(found.enumerated()), id: \.element.id) { i, one in
                            Button { pick(one) } label: {
                                HStack { Text(one.name).lineLimit(1); Spacer(); Text(one.key).foregroundStyle(Theme.muted) }
                                    .padding(.horizontal, 12).padding(.vertical, 8).contentShape(Rectangle())
                                    .background(RoundedRectangle(cornerRadius: 8).fill(i == at ? Theme.accent.opacity(0.13) : Color.clear))
                            }.buttonStyle(.plain).accessibilityAddTraits(i == at ? .isSelected : [])
                        }
                    }
                }.onChange(of: at) { _, now in if found.indices.contains(now) { list.scrollTo(found[now].id) } }
            }
        }
        .padding(8).frame(width: 520, height: 420)
        .onExitCommand { dismiss() }
        .onAppear { focused = true; look() }
        .onChange(of: typed) { _, _ in look() }
    }
}

/// Every key, in a window of its own that can stay open beside the text.
struct KeysView: View {
    @ObservedObject private var commands = Commands.shared
    init() {}
    /// Those that are the text's or the Mac's own, and cannot be changed.
    private static let own: [(String, String)] = [("Go to a sentence", "Click"), ("Play from a word", "⌘-click"), ("Previous or next turn", "⌘↑ ↓"), ("Split a turn, or join two", "Return, Backspace"),
        ("Speaker", "⌘K"), ("The next match, or the one before", "⌘G, ⇧⌘G"), ("New window", "⌘N")]
    private var all: [(String, String)] {
        let play = commands.shown["play"] ?? ""
        var all = [(t("Play and stop"), play.isEmpty ? t("Tab") : t("Tab") + ", " + play)]
        for (what, key) in KeysView.own { all.append((t(what), t(key))) }
        for (id, title) in Commands.titles where id != "play" { if let key = commands.shown[id], !key.isEmpty { all.append((t(title), key)) } }
        return all
    }
    var body: some View {
        ScrollView {
            VStack(spacing: 0) {
                ForEach(Array(all.enumerated()), id: \.offset) { _, row in
                    HStack { Text(row.0); Spacer(); Text(row.1).foregroundStyle(Theme.muted) }.padding(.vertical, 8).accessibilityElement(children: .combine)
                    Divider()
                }
                Button(t("Edit shortcuts")) { Delegate.shared.editKeys() }.controlSize(.large).padding(.top, 16)
            }.padding(24)
        }.font(Theme.small).background(Theme.ground).frame(width: 460, height: 560)
    }
}
