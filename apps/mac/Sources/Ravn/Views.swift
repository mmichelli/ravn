import SwiftUI
import UniformTypeIdentifiers

/// All of a window: the start page, or a transcript with what plays it.
struct WindowView: View {
    @ObservedObject var session: Session
    let player: Player
    @ObservedObject private var look = Look.shared

    init(session: Session, player: Player) { self.session = session; self.player = player }

    var body: some View {
        Group { if session.isOpen { EditView(session: session, player: player) } else { StartView(session: session) } }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Theme.ground)
            .font(Theme.small).tint(Theme.accent)
            .onChange(of: look.computer) { _, _ in session.wear() }
            .sheet(item: $session.sheet, onDismiss: { session.sheetGone() }) { sheet in
                Group {
                    switch sheet {
                    case .ask(let path, let ask): AskView(session: session, path: path, ask: ask)
                    case .export: ExportView(session: session)
                    case .versions(let all): VersionsView(session: session, all: all)
                    case .palette: PaletteView(session: session)
                    }
                }.font(Theme.small).tint(Theme.accent).background(Theme.ground)
            }
    }
}

struct StartView: View {
    @ObservedObject var session: Session
    @ObservedObject private var commands = Commands.shared
    @State private var over = false
    init(session: Session) { self.session = session }
    private var recent: [Recent] { Array(session.recent.prefix(8)) }

    var body: some View {
        // In the middle, and scrolled when there are more recordings than room.
        GeometryReader { room in ScrollView {
            VStack(spacing: 24) {
                VStack(spacing: 12) {
                    Text(t("Drop a recording or a transcript")).font(Theme.heading(29)).multilineTextAlignment(.center).accessibilityAddTraits(.isHeader)
                    Text(t("Your recordings stay on this computer"))
                        .font(Theme.reading).foregroundStyle(Theme.muted).multilineTextAlignment(.center).frame(maxWidth: 400)
                    HStack(spacing: 12) {
                        Button(t("Open a recording…")) { session.choose() }.mainButton().keyboardShortcut(.defaultAction).help(commands.tip("open"))
                        Button(t("Import a transcript…")) { session.choose(toImport: true) }.fontWeight(.semibold).help(t("Word, text, Markdown, subtitles or Whisper's JSON"))
                    }.buttonBorderShape(.capsule).controlSize(.large).padding(.top, 8)
                }
                .padding(36).frame(maxWidth: .infinity)
                .background(RoundedRectangle(cornerRadius: 12).fill(over ? Theme.accent.opacity(0.08) : Color.clear))
                .overlay(RoundedRectangle(cornerRadius: 12).strokeBorder(over ? Theme.accent : Theme.quiet, style: StrokeStyle(lineWidth: 2, dash: [7, 5])))
                if !recent.isEmpty {
                    VStack(spacing: 0) {
                        ForEach(recent) { r in
                            Button { Delegate.shared.open(r.path, from: session) } label: {
                                HStack {
                                    VStack(alignment: .leading, spacing: 4) {
                                        Text(r.name).fontWeight(.semibold).lineLimit(1)
                                        Text(r.folder ?? "").foregroundStyle(Theme.muted).lineLimit(1).truncationMode(.middle)
                                    }
                                    Spacer()
                                    Image(systemName: "chevron.right").foregroundStyle(Theme.muted).accessibilityHidden(true)
                                }.padding(.horizontal, 16).padding(.vertical, 8).contentShape(Rectangle())
                            }.buttonStyle(.plain)
                            if r.path != recent.last?.path { Divider().padding(.leading, 16) }
                        }
                    }.background(RoundedRectangle(cornerRadius: 12).fill(Theme.raised))
                }
                if session.broken { Text(t("Part of Ravn is missing. Install Ravn again.")).foregroundStyle(Theme.muted) }
            }.frame(maxWidth: 560).padding(24).frame(maxWidth: .infinity, minHeight: room.size.height)
        } }
        .overlay(alignment: .bottom) { ToastView(session: session).padding(.bottom, 24) }
        .onDrop(of: [UTType.fileURL], isTargeted: $over) { given in
            for one in given {
                _ = one.loadObject(ofClass: URL.self) { url, _ in
                    guard let path = url?.path else { return }
                    DispatchQueue.main.async { Delegate.shared.open(path) }
                }
            }
            return !given.isEmpty
        }
    }
}

struct ToastView: View {
    @ObservedObject var session: Session
    var body: some View {
        if let toast = session.toast {
            HStack(spacing: 12) {
                Text(toast.text).fixedSize(horizontal: false, vertical: true)
                if let button = toast.button { Button(button) { session.toastPressed() }.fontWeight(.semibold) }
            }
            .padding(.horizontal, 16).padding(.vertical, 12)
            .background(Solid()).floating()
            .frame(maxWidth: 520).padding(.horizontal, 24)
            .transition(.opacity)
        }
    }
}


/// From the top: what is to be settled, what is looked for, and the text with its picture; low over them the bar.
struct EditView: View {
    @ObservedObject var session: Session
    let player: Player
    init(session: Session, player: Player) { self.session = session; self.player = player }

    var body: some View {
        GeometryReader { space in
            VStack(spacing: 0) {
                banner.transition(.move(edge: .top).combined(with: .opacity))
                if session.finding { FindView(session: session) }
                Drawn(view: session.beside)
                    .overlay(alignment: .top) {
                        if let done = session.state?.progress { ProgressView(value: min(max(done, 0), 1)).progressViewStyle(.linear).accessibilityLabel(session.state?.note ?? "") }
                    }
                    .overlay(alignment: .bottom) { BelowView(session: session, player: player, narrow: space.size.width < 640) }
            }
            .animation(Motion.animation, value: session.state?.banner)
        }
    }

    @ViewBuilder private var banner: some View {
        if session.broken {
            BannerView(text: t("Part of Ravn has stopped. What was saved is in the file: close this window and open it again."), button: nil, press: {})
        } else if let banner = session.state?.banner {
            BannerView(text: banner.text, button: banner.button, press: { session.bannerPressed() })
        }
    }
}

struct BannerView: View {
    let text: String
    let button: String?
    let press: () -> Void
    var body: some View {
        HStack(spacing: 12) {
            Text(text).fixedSize(horizontal: false, vertical: true)
            if let button { Button(button, action: press).fontWeight(.semibold) }
        }
        .frame(maxWidth: .infinity).padding(.horizontal, 16).padding(.vertical, 8)
        .background(Theme.accent.opacity(0.14))
    }
}

struct FindView: View {
    @ObservedObject var session: Session
    @FocusState private var focused: Bool
    init(session: Session) { self.session = session }

    var body: some View {
        VStack(spacing: 8) {
            HStack(spacing: 8) {
                TextField(t("Find a word, or a time such as 12:34"), text: $session.what)
                    .focused($focused)
                    .onSubmit { session.findNext(nil) }
                    .onKeyPress(keys: [.return]) { press in
                        guard press.modifiers.contains(.shift) else { return .ignored }
                        session.findBefore(nil)
                        return .handled
                    }
                Text(session.count).monospacedDigit().foregroundStyle(Theme.muted).frame(minWidth: 70, alignment: .leading)
                IconButton(icon: "chevron.up", tip: "The one before (⇧Return)") { session.findBefore(nil) }
                IconButton(icon: "chevron.down", tip: "The next (Return)") { session.findNext(nil) }
                Toggle(t("Whole words"), isOn: Binding(get: { session.whole }, set: { (session.whole, session.wholeForNow) = ($0, false) })).toggleStyle(.checkbox)
                IconButton(icon: "xmark", tip: "Close") { session.endFind() }
            }
            if !session.also.isEmpty {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        Text(t("Also spelled")).foregroundStyle(Theme.muted)
                        ForEach(session.also, id: \.word) { other in
                            Toggle("\(other.word)  \(other.count)", isOn: Binding(get: { session.chosenToo.contains(other.word) }, set: { session.take(along: other.word, $0) }))
                                .toggleStyle(.button)
                        }
                    }.padding(.vertical, 1)
                }
            }
            if session.replacing {
                HStack(spacing: 8) {
                    TextField(t("Replace with"), text: $session.with).onSubmit { session.replace(all: false) }
                    Button(t("Replace")) { session.replace(all: false) }
                    Button(t("Replace all")) { session.replace(all: true) }
                }
            }
        }
        .textFieldStyle(.roundedBorder).frame(maxWidth: 720).padding(.horizontal, 16).padding(.vertical, 8).frame(maxWidth: .infinity)
        .background(Theme.ground)
        .onExitCommand { session.endFind() }
        .onAppear { focused = true }
        .onChange(of: session.findAsked) { _, _ in focused = true }
        .onChange(of: session.what) { _, _ in session.sought() }
        .onChange(of: session.whole) { _, _ in session.look(go: true) }
    }
}

/// A button with a picture: its tip is also what VoiceOver says.
struct IconButton: View {
    let icon: String
    let tip: String
    var size: CGFloat = 24
    let press: () -> Void
    var body: some View {
        Button(action: press) { Image(systemName: icon).frame(width: size, height: size).contentShape(Rectangle()) }
            .buttonStyle(.borderless).help(t(tip)).accessibilityLabel(t(tip))
    }
}

/// A button for one of the core's actions: its tip says its name and its key.
struct CommandButton: View {
    let session: Session
    let id: String
    let icon: String
    let size: CGFloat
    @ObservedObject private var commands = Commands.shared
    init(_ session: Session, _ id: String, _ icon: String, size: CGFloat = 34) { self.session = session; self.id = id; self.icon = icon; self.size = size }
    var body: some View {
        Button { session.run(id) } label: { Image(systemName: icon).frame(width: size, height: size).contentShape(Rectangle()) }
            .buttonStyle(.borderless).help(commands.tip(id)).accessibilityLabel(Commands.title(id))
    }
}

/// Lies behind a card, so that a click beside its buttons does not land in the text.
struct Solid: NSViewRepresentable {
    final class Plate: NSView {
        override func mouseDown(with event: NSEvent) {}
        override func resetCursorRects() { addCursorRect(bounds, cursor: .arrow) }
    }
    func makeNSView(context: Context) -> Plate { Plate() }
    func updateNSView(_ view: Plate, context: Context) {}
}

/// What floats low over the text: the bar, the card that is up, and above them what is told.
struct BelowView: View {
    @ObservedObject var session: Session
    let player: Player
    let narrow: Bool
    var body: some View {
        VStack(spacing: 12) {
            ToastView(session: session)
            if session.isAway {
                Button(t("Back to the sound")) { session.backToSound(nil) }.mainButton().buttonBorderShape(.capsule).controlSize(.large).transition(.opacity)
            }
            VStack(spacing: 8) {
                if let card = session.card {
                    Group {
                        switch card {
                        case .timing: TimingCard(session: session)
                        case .dress: DressCard(session: session)
                        case .picked: PickedCard(session: session)
                        }
                    }.padding(8).background(Solid()).floating().transition(.opacity)
                }
                PlayerView(session: session, player: player, narrow: narrow).background(Solid()).floating()
            }
            .background(GeometryReader { all in
                Color.clear.onAppear { session.stands(high: all.size.height) }.onChange(of: all.size.height) { _, now in session.stands(high: now) }
            })
        }.frame(maxWidth: 760).padding(.horizontal, 14).padding(.bottom, 14)
    }
}

/// The text and the recording brought together: here and now, a little earlier or later, or by listening.
struct TimingCard: View {
    @ObservedObject var session: Session
    private static let steps: [(name: String, by: Double)] = [("−1 s", -1), ("−0.1 s", -0.1), ("+0.1 s", 0.1), ("+1 s", 1)]
    private var pins: String {
        let all = (session.state?.pins ?? []).sorted()
        guard let first = all.first, let last = all.last else { return "" }
        return all.count == 1 ? fill("Synced at {time}", ["time": clock(first)]) : fill("Synced at {a} and {b}", ["a": clock(first), "b": clock(last)])
    }
    init(session: Session) { self.session = session }
    var body: some View {
        // Where it is synced goes on a line of its own when there is no room beside the buttons.
        ViewThatFits(in: .horizontal) {
            HStack(spacing: 12) { buttons; said; shut }
            VStack(spacing: 8) { HStack(spacing: 12) { buttons; shut }; said }
        }
    }
    @ViewBuilder @MainActor private var buttons: some View {
        Button(t("Sync")) { session.sync() }.mainButton()
        HStack(spacing: 4) {
            ForEach(TimingCard.steps, id: \.name) { step in Button(t(step.name)) { session.moveTimes(step.by) }.monospacedDigit().help(t(step.by < 0 ? "Earlier" : "Later")) }
        }
        Button(t("Auto-sync")) { session.run("fit") }
    }
    @ViewBuilder private var said: some View { if !pins.isEmpty { Text(pins).monospacedDigit().foregroundStyle(Theme.muted).lineLimit(1).fixedSize() } }
    @MainActor private var shut: some View { IconButton(icon: "xmark", tip: "Close (Esc)") { session.toggle(.timing) } }
}

/// How the whole text is set.
struct DressCard: View {
    @ObservedObject var session: Session
    private var now: Dress { session.state?.dress ?? Dress() }
    init(session: Session) { self.session = session }
    var body: some View {
        ViewThatFits(in: .horizontal) {
            HStack(spacing: 16) { font; size; apart }
            VStack(spacing: 8) { HStack(spacing: 16) { font; size }; apart }
        }
    }
    @MainActor private var font: some View {
        Picker(t("Text style"), selection: Binding(get: { now.font }, set: { new in session.dress { $0.font = new } })) {
            Text(t("Sans")).tag("plain")
            Text(t("Serif")).tag("serif")
            Text(t("Mono")).tag("typewriter")
        }.pickerStyle(.segmented).labelsHidden().fixedSize()
    }
    @MainActor private var size: some View {
        HStack(spacing: 4) {
            CommandButton(session, "smaller", "minus", size: 24)
            Text(String(now.size)).monospacedDigit().frame(minWidth: 24)
            CommandButton(session, "larger", "plus", size: 24)
        }
    }
    @MainActor private var apart: some View {
        Picker(t("Line spacing"), selection: Binding(get: { now.apart }, set: { new in session.dress { $0.apart = new } })) {
            Text(t("Tight")).tag(125)
            Text(t("Normal")).tag(145)
            Text(t("Loose")).tag(175)
        }.pickerStyle(.segmented).labelsHidden().fixedSize().help(t("Line spacing"))
    }
}

/// What can be done to the look of what is selected.
struct PickedCard: View {
    let session: Session
    @ObservedObject private var commands = Commands.shared
    init(session: Session) { self.session = session }
    var body: some View {
        HStack(spacing: 4) {
            CommandButton(session, "bold", "bold")
            CommandButton(session, "italic", "italic")
            CommandButton(session, "underline", "underline")
            ForEach(["yellow", "green", "blue"], id: \.self) { colour in
                Button { session.run("mark-" + colour) } label: {
                    Circle().fill(Color(nsColor: Theme.marks[colour] ?? .clear)).overlay(Circle().strokeBorder(Theme.quiet, lineWidth: 1))
                        .frame(width: 18, height: 18).frame(width: 34, height: 34).contentShape(Rectangle())
                }.buttonStyle(.plain).help(commands.tip("mark-" + colour)).accessibilityLabel(Commands.title("mark-" + colour))
            }
            CommandButton(session, "plain", "eraser")
        }
    }
}

/// What plays the recording: all of it as a line along the top edge, and the controls.
struct PlayerView: View {
    @ObservedObject var session: Session
    @ObservedObject var player: Player
    /// A narrow window gives up what is on the keyboard anyway.
    let narrow: Bool
    @ObservedObject private var commands = Commands.shared
    init(session: Session, player: Player, narrow: Bool) { self.session = session; self.player = player; self.narrow = narrow }
    private var there: Bool { session.state?.recording != nil }
    private var playTip: String { player.playing ? "Stop (Tab)" : "Play (Tab)" }

    var body: some View {
        HStack(spacing: 8) {
            sound.disabled(!there)
            CommandButton(session, "checked", "checkmark")
            Button { session.run("style") } label: { Text(verbatim: "Aa").fontWeight(.semibold).frame(width: 34, height: 34).contentShape(Rectangle()) }
                .buttonStyle(.borderless).help(commands.tip("style")).accessibilityLabel(Commands.title("style"))
        }
        .padding(.horizontal, 12).padding(.top, 12).padding(.bottom, 8)
        // The line lies on the edge, between the round corners; what can be taken hold of is higher than what is seen.
        .overlay(alignment: .top) { if there { Drawn(view: session.slider).frame(height: Whole.handle).padding(.horizontal, 12).offset(y: (Whole.line - Whole.handle) / 2) } }
    }

    @ViewBuilder @MainActor private var sound: some View {
        if !narrow { CommandButton(session, "back", "gobackward.5") }
        Button { session.playStop() } label: {
            Image(systemName: player.playing ? "pause.fill" : "play.fill").font(.system(size: 14)).foregroundStyle(Theme.onFill)
                .frame(width: 34, height: 34).background(Circle().fill(Theme.accent)).contentShape(Circle())
        }.buttonStyle(.plain).help(t(playTip)).accessibilityLabel(t(playTip))
        if !narrow { CommandButton(session, "on", "goforward.5") }
        Text(clock(player.time)).monospacedDigit().frame(minWidth: 56)
        if there && session.hasWaves { Drawn(view: session.strip).frame(height: 32) } else { Spacer() }
        if !narrow { Text(clock(session.length)).monospacedDigit().foregroundStyle(Theme.muted) }
        if !narrow { CommandButton(session, "slower", "minus") }
        Text(String(format: "%.1f×", player.speed)).monospacedDigit().frame(minWidth: 36)
        if !narrow { CommandButton(session, "faster", "plus") }
    }
}
