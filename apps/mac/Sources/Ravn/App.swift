import AppKit
import SwiftUI

@main enum Ravn {
    @MainActor static func main() {
        // Writing to a core that has stopped must fail quietly, not end the app.
        signal(SIGPIPE, SIG_IGN)
        let app = NSApplication.shared
        app.setActivationPolicy(.regular)
        app.delegate = Delegate.shared
        app.run()
    }
}

/// The app: its windows, one for each transcript, and its menus.
@MainActor final class Delegate: NSObject, NSApplicationDelegate, NSWindowDelegate {
    static let shared = Delegate()
    private var sessions: [Session] = []
    private var corner = NSPoint.zero
    private var worded = false
    private var keys: NSWindow?, settings: NSWindow?
    /// Keeps what is chosen in the settings, while they are up.
    private var keeper: Service?
    private var quitting = false

    func applicationWillFinishLaunching(_ notification: Notification) {
        NSWindow.allowsAutomaticWindowTabbing = false
        Theme.wearFonts()
        makeMenus()
    }
    /// What the app was started to open has been asked for by now.
    func applicationDidFinishLaunching(_ notification: Notification) {
        if sessions.isEmpty { newWindow(nil) }
        NSApp.activate(ignoringOtherApps: true)
    }
    func application(_ application: NSApplication, open urls: [URL]) { for url in urls where url.isFileURL { open(url.path) } }
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        if sessions.isEmpty { newWindow(nil) }
        return true
    }

    // ---- windows ----

    private func session(_ then: @escaping (Session) -> Void) {
        let s = Session()
        sessions.append(s)
        s.start { [weak self, weak s] in
            guard let self, let s else { return }
            // The first to answer brings the words the menus are in.
            if !self.worded { self.worded = true; self.makeMenus() }
            s.show()
            then(s)
        }
    }
    @objc func newWindow(_ sender: Any?) { session { _ in } }
    /// One transcript, one window: in the one that asks if nothing is open there, or in an empty one, or in a new one.
    func open(_ path: String, from: Session? = nil) {
        let real = URL(fileURLWithPath: path).resolvingSymlinksInPath().path
        if let there = sessions.first(where: { $0.state?.path == real || $0.state?.recording == real }) { there.window?.makeKeyAndOrderFront(nil); return }
        if let free = ([from].compactMap { $0 } + sessions).first(where: { !$0.isOpen && !$0.taken && $0.window != nil }) { free.open(real); free.window?.makeKeyAndOrderFront(nil); return }
        session { $0.open(real) }
    }
    @objc func choose(_ sender: Any?) {
        if let s = NSApp.keyWindow?.delegate as? Session { s.choose() } else if let s = sessions.first { s.choose() } else { session { $0.choose() } }
    }
    @objc func importOne(_ sender: Any?) {
        if let s = NSApp.keyWindow?.delegate as? Session { s.choose(toImport: true) } else { session { $0.choose(toImport: true) } }
    }
    func place(_ window: NSWindow) { corner = window.cascadeTopLeft(from: corner) }
    func gone(_ session: Session) { sessions.removeAll { $0 === session } }

    // ---- quitting ----

    func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
        if quitting { return .terminateLater }
        guard !sessions.isEmpty else { return .terminateNow }
        quitting = true
        // Not before this has returned: a window with nothing to save answers at once.
        DispatchQueue.main.async { self.leaveAll() }
        return .terminateLater
    }
    private func leaveAll() {
        var left = sessions.count, all = true
        for s in sessions {
            s.leave { went in
                left -= 1
                all = all && went
                if left == 0 { self.quitting = false; NSApp.reply(toApplicationShouldTerminate: all) }
            }
        }
    }

    // ---- windows of the app's own ----

    private func window(_ title: String, _ view: some View) -> NSWindow {
        let w = NSWindow(contentViewController: NSHostingController(rootView: view))
        w.title = t(title)
        w.styleMask = [.titled, .closable]
        w.isReleasedWhenClosed = false
        w.isRestorable = false
        w.delegate = self
        w.center()
        return w
    }
    @objc func showKeys(_ sender: Any?) {
        if keys == nil { keys = window("Keys", KeysView()) }
        keys?.makeKeyAndOrderFront(nil)
    }
    @objc func showSettings(_ sender: Any?) {
        if settings == nil {
            let service = Service()
            keeper = service
            service.hello { _ in }
            settings = window("Settings", SettingsView { cmd, args, then in _ = service.send(cmd, args, then: then) })
        }
        settings?.makeKeyAndOrderFront(nil)
    }
    /// Somebody was forgotten in the settings: each window says so when it is asked who speaks.
    func voicesChanged() { for s in sessions { s.ask("voices", quiet: true) } }
    func windowWillClose(_ notification: Notification) {
        let w = notification.object as? NSWindow
        if w === settings { settings = nil; keeper?.end(); keeper = nil }
        if w === keys { keys = nil }
    }
    @objc func about(_ sender: Any?) {
        NSApp.orderFrontStandardAboutPanel(options: [.credits: NSAttributedString(string: t("Transcribes recordings and lets you correct them, on your own computer."), attributes: [.font: NSFont.systemFont(ofSize: 11), .foregroundColor: NSColor.labelColor])])
    }
    @objc func website(_ sender: Any?) { if let url = URL(string: "https://ravn.michelli.no") { NSWorkspace.shared.open(url) } }

    // ---- menus ----

    /// An item of a menu.  Without a target it goes to the window in front, which says whether it can be done.
    private func item(_ title: String, _ action: Selector?, _ key: String = "", _ held: NSEvent.ModifierFlags = .command, hidden: Bool = false) -> NSMenuItem {
        let i = NSMenuItem(title: t(title), action: action, keyEquivalent: key)
        if !key.isEmpty { i.keyEquivalentModifierMask = held }
        // A second key for the same thing.
        if hidden { i.isHidden = true; i.allowsKeyEquivalentWhenHidden = true }
        return i
    }
    private func menu(_ title: String, _ items: [NSMenuItem]) -> NSMenuItem {
        let m = NSMenu(title: t(title)), i = NSMenuItem(title: t(title), action: nil, keyEquivalent: "")
        for x in items { m.addItem(x) }
        i.submenu = m
        return i
    }
    private func key(_ code: Int) -> String { UnicodeScalar(UInt32(code)).map { String(Character($0)) } ?? "" }

    private func makeMenus() {
        let line = { NSMenuItem.separator() }
        let (up, down, left, right) = (key(NSUpArrowFunctionKey), key(NSDownArrowFunctionKey), key(NSLeftArrowFunctionKey), key(NSRightArrowFunctionKey))
        let (f7, f8) = (key(NSF7FunctionKey), key(NSF8FunctionKey))
        let services = menu("Services", [])
        let speakers = (1...9).map { n -> NSMenuItem in
            let i = NSMenuItem(title: fill("Speaker {n}", ["n": String(n)]), action: #selector(Session.giveTo(_:)), keyEquivalent: String(n))
            i.tag = n
            return i
        }
        let app = menu("Ravn", [
            item("About Ravn", #selector(about(_:))), line(), item("Settings…", #selector(showSettings(_:)), ","), line(), services, line(),
            item("Hide Ravn", #selector(NSApplication.hide(_:)), "h"), item("Hide others", #selector(NSApplication.hideOtherApplications(_:)), "h", [.command, .option]),
            item("Show all", #selector(NSApplication.unhideAllApplications(_:))), line(), item("Quit Ravn", #selector(NSApplication.terminate(_:)), "q"),
        ])
        let file = menu("File", [
            item("New window", #selector(newWindow(_:)), "n"), item("Open…", #selector(choose(_:)), "o"), item("Import a transcript…", #selector(importOne(_:)), "o", [.command, .shift]), line(),
            item("Export…", #selector(Session.showExport(_:)), "e"), item("Earlier versions", #selector(Session.earlier(_:))), line(), item("Close", #selector(NSWindow.performClose(_:)), "w"),
        ])
        let edit = menu("Edit", [
            item("Undo", #selector(Session.stepBack(_:)), "z"), item("Redo", #selector(Session.stepOn(_:)), "z", [.command, .shift]), line(),
            item("Cut", #selector(NSText.cut(_:)), "x"), item("Copy", #selector(NSText.copy(_:)), "c"), item("Copy as a quote", #selector(Session.quote(_:)), "c", [.command, .shift]),
            item("Paste", #selector(NSText.paste(_:)), "v"), item("Select all", #selector(NSText.selectAll(_:)), "a"), line(),
            item("Find", #selector(Session.find(_:)), "f"), item("Find and replace", #selector(Session.findAndReplace(_:)), "f", [.command, .option]),
            item("The next match", #selector(Session.findNext(_:)), "g"), item("The match before", #selector(Session.findBefore(_:)), "g", [.command, .shift]),
        ])
        let playing = menu("Playing", [
            // Tab works in the text only: in a field it goes to the next one.
            item("Play (Tab)", #selector(Session.playStop(_:)), "p", [.command, .option]), item("Play from the cursor", #selector(Session.playHere(_:)), "j"), item("Back to the sound", #selector(Session.backToSound(_:))), line(),
            item("Five seconds back", #selector(Session.fiveBack(_:)), left, [.command, .option]), item("Five seconds on", #selector(Session.fiveOn(_:)), right, [.command, .option]), line(),
            item("Slower", #selector(Session.slower(_:)), "-", [.command, .control]), item("Faster", #selector(Session.faster(_:)), "+", [.command, .control]),
            // Where + is typed with Shift.
            item("Faster", #selector(Session.faster(_:)), "=", [.command, .control], hidden: true),
        ])
        let turns: [NSMenuItem] = [
            item("The turn before", #selector(Session.turnBefore(_:)), up), item("The turn after", #selector(Session.turnAfter(_:)), down), line(),
            item("Next doubtful word", #selector(Session.nextDoubt(_:)), f8, []), item("The doubtful word before", #selector(Session.doubtBefore(_:)), f8, [.shift]),
            item("Next doubtful word", #selector(Session.nextDoubt(_:)), "d", hidden: true), item("The doubtful word before", #selector(Session.doubtBefore(_:)), "d", [.command, .shift], hidden: true), line(),
            item("Checked to here", #selector(Session.checkedHere(_:)), "\r"), item("Not checked from here", #selector(Session.notCheckedHere(_:)), "\r", [.command, .shift]),
            item("The first turn that is not checked", #selector(Session.firstUnchecked(_:)), f7, []), line(),
            item("Find the time of each word", #selector(Session.findTimes(_:))), line(),
            item("Who says this?", #selector(Session.whoHere(_:)), "k"),
        ]
        let transcript = menu("Transcript", turns + speakers)
        let windows = menu("Window", [
            item("Minimise", #selector(NSWindow.performMiniaturize(_:)), "m"), item("Zoom", #selector(NSWindow.performZoom(_:))), item("Full screen", #selector(NSWindow.toggleFullScreen(_:)), "f", [.command, .control]), line(),
            item("Bring all to front", #selector(NSApplication.arrangeInFront(_:))),
        ])
        let help = menu("Help", [item("Keys", #selector(showKeys(_:)), "?"), item("Ravn on the web", #selector(website(_:)))])
        let bar = NSMenu()
        for m in [app, file, edit, playing, transcript, windows, help] { bar.addItem(m) }
        NSApp.mainMenu = bar
        NSApp.servicesMenu = services.submenu
        NSApp.windowsMenu = windows.submenu
        NSApp.helpMenu = help.submenu
    }
}
