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
@MainActor final class Delegate: NSObject, NSApplicationDelegate, NSWindowDelegate, NSMenuItemValidation {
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
        // Before all others: a key of Ravn's may be one the text or a field would take.
        NSEvent.addLocalMonitorForEvents(matching: .keyDown) { event in MainActor.assumeIsolated { Commands.shared.press(event) } ? nil : event }
        let timer = Timer(timeInterval: 2, target: self, selector: #selector(followKeys), userInfo: nil, repeats: true)
        timer.tolerance = 1
        RunLoop.main.add(timer, forMode: .common)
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
            s.readKeys()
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
    private func choose(toImport: Bool) { if let s = sessions.first { s.choose(toImport: toImport) } else { session { $0.choose(toImport: toImport) } } }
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

    // ---- what can be done without a transcript ----

    func run(_ id: String) {
        switch id {
        case "open": choose(toImport: false)
        case "import": choose(toImport: true)
        case "settings": showSettings()
        case "keys": showKeys()
        case "keymap": editKeys()
        case "about": about()
        case "close": NSApp.keyWindow?.performClose(nil)
        case "keys-vscode", "keys-vim", "keys-emacs": use(keys: String(id.dropFirst(5)))
        default: break
        }
    }
    /// From the menus, when no transcript's window is in front.
    @objc func command(_ sender: Any?) { if let id = (sender as? NSMenuItem)?.representedObject as? String { run(id) } }
    func validateMenuItem(_ item: NSMenuItem) -> Bool {
        guard let id = item.representedObject as? String else { return true }
        if id == "close" { return NSApp.keyWindow != nil }
        return id != "palette" && Commands.ofTheApp.contains(id)
    }

    @objc private func followKeys() { if Commands.shared.old { readKeys() } }
    /// Each window's core has to read them.
    private func readKeys() {
        for s in sessions where s.window != nil { s.readKeys() }
        if sessions.isEmpty { keeper?.send("keymap", ["mac": true]) { Commands.shared.take($0) } }
    }
    /// Edit with the keys of another program.
    func use(keys set: String) {
        let service = sessions.first { !$0.service.stopped }?.service ?? keeper
        service?.send("settings", ["keys": set]) { [weak self] _ in self?.readKeys() }
    }
    func keysChanged() {
        makeMenus()
        for s in sessions { s.keysChanged() }
    }
    /// Open the file of keys in the text editor; the core makes it when there is none.
    func editKeys() {
        guard let s = sessions.first(where: { !$0.service.stopped }) else { session { [weak self] _ in self?.editKeys() }; return }
        s.ask("keymap", ["mac": true, "on": true]) { r in
            guard let path = r.path else { return }
            if !NSWorkspace.shared.open(URL(fileURLWithPath: path)) { s.say(fill("Your keys are in {path}", ["path": path])) }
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
    private func showKeys() {
        if keys == nil { keys = window("Keyboard shortcuts", KeysView()) }
        keys?.makeKeyAndOrderFront(nil)
    }
    private func showSettings() {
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
    private func about() {
        NSApp.orderFrontStandardAboutPanel(options: [.credits: NSAttributedString(string: t("Transcribes recordings and lets you correct them, on your own computer."), attributes: [.font: NSFont.systemFont(ofSize: 11), .foregroundColor: NSColor.labelColor])])
    }
    @objc func website(_ sender: Any?) { if let url = URL(string: "https://ravn.michelli.no") { NSWorkspace.shared.open(url) } }

    // ---- menus ----

    /// One of the core's actions, with the key it has.
    private func item(_ id: String, _ title: String? = nil) -> NSMenuItem {
        let i = Commands.item(id, title)
        Commands.shared.show(for: id, on: i)
        return i
    }
    /// What only a Mac has in its menus.  Its key is the Mac's, unless the user or Ravn has it for something else.
    private func own(_ title: String, _ action: Selector?, _ key: String = "") -> NSMenuItem {
        let i = NSMenuItem(title: t(title), action: action, keyEquivalent: "")
        if !key.isEmpty { Commands.shared.show(own: key, on: i) }
        return i
    }
    private func menu(_ title: String, _ items: [NSMenuItem]) -> NSMenuItem {
        let m = NSMenu(title: t(title)), i = NSMenuItem(title: t(title), action: nil, keyEquivalent: "")
        for x in items { m.addItem(x) }
        i.submenu = m
        return i
    }

    private func makeMenus() {
        let line = { NSMenuItem.separator() }
        let services = menu("Services", [])
        let app = menu("Ravn", [
            item("about"), line(), item("settings", "Settings…"), item("keymap"), line(), services, line(),
            own("Hide Ravn", #selector(NSApplication.hide(_:)), "cmd+h"), own("Hide others", #selector(NSApplication.hideOtherApplications(_:)), "alt+cmd+h"),
            own("Show all", #selector(NSApplication.unhideAllApplications(_:))), line(), own("Quit Ravn", #selector(NSApplication.terminate(_:)), "cmd+q"),
        ])
        let file = menu("File", [
            own("New window", #selector(newWindow(_:)), "cmd+n"), item("open", "Open…"), item("import"), line(),
            item("export", "Export…"), item("earlier"), item("another"), line(), item("close", "Close"),
        ])
        // The Mac's keys for these work beside Ravn's own.
        let again = own("The next match", #selector(Session.findNext(_:)), "cmd+g"), before = own("The match before", #selector(Session.findBefore(_:)), "shift+cmd+g")
        for i in [again, before] { i.isHidden = true; i.allowsKeyEquivalentWhenHidden = true }
        let edit = menu("Edit", [
            item("undo"), item("redo"), line(),
            own("Cut", #selector(NSText.cut(_:)), "cmd+x"), own("Copy", #selector(NSText.copy(_:)), "cmd+c"), item("quote"),
            own("Paste", #selector(NSText.paste(_:)), "cmd+v"), own("Select all", #selector(NSText.selectAll(_:)), "cmd+a"), line(),
            item("find"), item("replace"), item("find-next"), item("find-back"), again, before, line(),
            item("palette"),
        ])
        let look = menu("Text style", [
            item("bold"), item("italic"), item("underline"), line(), item("mark-yellow"), item("mark-green"), item("mark-blue"), line(), item("plain"), line(),
            item("larger"), item("smaller"), item("usual-size"), item("style"),
        ])
        let playing = menu("Playing", [
            item("play", "Play (Tab)"), item("play-here"), own("Back to the sound", #selector(Session.backToSound(_:))), line(), item("back"), item("on"), item("slower"), item("faster"), line(),
            item("timing"), item("fit"), line(), item("video"), item("subtitles"),
        ])
        let speakers = (1...9).map { (n: Int) -> NSMenuItem in item("speaker-\(n)") }
        let turns: [NSMenuItem] = [
            own("Previous turn", #selector(Session.turnBefore(_:)), "cmd+up"), own("Next turn", #selector(Session.turnAfter(_:)), "cmd+down"), item("place-back"), item("place-on"), line(),
            item("doubt"), item("doubt-back"), line(), item("checked"), item("unchecked"), item("go-on"), line(), own("Speaker", #selector(Session.whoHere(_:)), "cmd+k"),
        ]
        let transcript = menu("Transcript", turns + speakers)
        let windows = menu("Window", [
            own("Minimise", #selector(NSWindow.performMiniaturize(_:)), "cmd+m"), own("Zoom", #selector(NSWindow.performZoom(_:))), own("Full screen", #selector(NSWindow.toggleFullScreen(_:)), "ctrl+cmd+f"), line(),
            own("Bring all to front", #selector(NSApplication.arrangeInFront(_:))),
        ])
        let help = menu("Help", [item("keys"), own("Ravn on the web", #selector(website(_:)))])
        let bar = NSMenu()
        for m in [app, file, edit, look, playing, transcript, windows, help] { bar.addItem(m) }
        NSApp.mainMenu = bar
        NSApp.servicesMenu = services.submenu
        NSApp.windowsMenu = windows.submenu
        NSApp.helpMenu = help.submenu
    }
}
