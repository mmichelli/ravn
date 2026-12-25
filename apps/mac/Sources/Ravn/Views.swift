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
            .overlay(alignment: .bottom) { ToastView(session: session).padding(.bottom, session.isOpen ? 110 : 24) }
            .tint(Theme.accent)
            .onChange(of: look.computer) { _, _ in session.wear() }
            .sheet(item: $session.sheet, onDismiss: { session.sheetGone() }) { sheet in
                Group {
                    switch sheet {
                    case .ask(let path, let ask): AskView(session: session, path: path, ask: ask)
                    case .export: ExportView(session: session)
                    case .versions(let all): VersionsView(session: session, all: all)
                    }
                }.tint(Theme.accent)
            }
    }
}

struct StartView: View {
    @ObservedObject var session: Session
    @State private var over = false

    var body: some View {
        ScrollView {
            VStack(spacing: 22) {
                VStack(spacing: 12) {
                    Text(t("Drop a recording here")).font(Theme.heading(29)).multilineTextAlignment(.center).accessibilityAddTraits(.isHeader)
                    Text(t("Ravn writes down what is said, on this computer. Then you correct it while you listen."))
                        .font(.system(size: 17)).foregroundStyle(Theme.muted).multilineTextAlignment(.center).frame(maxWidth: 400)
                    Button(t("Choose a file…")) { session.choose() }.mainButton().controlSize(.large).padding(.top, 8).keyboardShortcut(.defaultAction)
                }
                .padding(.vertical, 40).padding(.horizontal, 44).frame(maxWidth: .infinity)
                .background(RoundedRectangle(cornerRadius: 18).fill(over ? Theme.accent.opacity(0.08) : Color.clear))
                .overlay(RoundedRectangle(cornerRadius: 18).strokeBorder(over ? Theme.accent : Theme.muted.opacity(0.45), style: StrokeStyle(lineWidth: 2, dash: [7, 5])))
                if !session.recent.isEmpty {
                    VStack(spacing: 0) {
                        ForEach(session.recent) { r in
                            Button { Delegate.shared.open(r.path, from: session) } label: {
                                HStack {
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(r.name).font(.system(size: 15)).lineLimit(1)
                                        Text(r.folder ?? "").font(.callout).foregroundStyle(Theme.muted).lineLimit(1).truncationMode(.middle)
                                    }
                                    Spacer()
                                    Image(systemName: "chevron.right").foregroundStyle(Theme.muted).accessibilityHidden(true)
                                }.padding(.horizontal, 14).padding(.vertical, 9).contentShape(Rectangle())
                            }.buttonStyle(.plain)
                            if r.path != session.recent.last?.path { Divider().padding(.leading, 14) }
                        }
                    }.background(RoundedRectangle(cornerRadius: 12).fill(Theme.raised))
                }
                if session.broken { Text(t("Part of Ravn is missing. Install Ravn again.")).foregroundStyle(Theme.muted) }
            }.frame(maxWidth: 560).padding(28).frame(maxWidth: .infinity)
        }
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
                if let button = toast.button { Button(button) { session.toastPressed() } }
            }
            .padding(.horizontal, 18).padding(.vertical, 10)
            .background(RoundedRectangle(cornerRadius: 18).fill(Theme.raised).shadow(color: .black.opacity(0.22), radius: 10, y: 3))
            .frame(maxWidth: 520).padding(.horizontal, 20)
            .transition(.opacity)
        }
    }
}

/// The text view, which the session keeps.
struct PaperView: NSViewRepresentable {
    let paper: Paper
    func makeNSView(context: Context) -> NSScrollView { paper.scroll }
    func updateNSView(_ view: NSScrollView, context: Context) {}
}

struct EditView: View {
    @ObservedObject var session: Session
    @ObservedObject var player: Player

    var body: some View {
        VStack(spacing: 0) {
            if session.broken { BannerView(text: t("Part of Ravn has stopped. What was saved is in the file: close this window and open it again."), button: nil) {} }
            else if let banner = session.state?.banner { BannerView(text: banner.text, button: banner.button) { session.bannerPressed() } }
            if session.finding { FindView(session: session) }
            PaperView(paper: session.paper)
                .overlay(alignment: .top) {
                    if let done = session.state?.progress { ProgressView(value: min(max(done, 0), 1)).progressViewStyle(.linear).accessibilityLabel(session.state?.note ?? "") }
                }
                .overlay(alignment: .bottom) {
                    if player.playing && !session.following {
                        Button(t("Back to the sound")) { session.backToSound(nil) }.mainButton().controlSize(.large).padding(.bottom, 14).transition(.opacity)
                    }
                }
            Divider()
            BarView(session: session, player: player)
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
            if let button { Button(button, action: press) }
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
                Toggle(t("Whole words"), isOn: $session.whole).toggleStyle(.checkbox)
                IconButton(icon: "xmark", tip: "Close") { session.endFind() }
            }
            if !session.also.isEmpty {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        Text(t("Also spelled")).foregroundStyle(Theme.muted)
                        ForEach(session.also, id: \.word) { other in
                            Toggle("\(other.word)  \(other.count)", isOn: Binding(get: { session.chosenToo.contains(other.word) }, set: { session.take(along: other.word, $0) }))
                                .toggleStyle(.button).help(t("Find and replace this too"))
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
        .background(Theme.raised)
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
    let press: () -> Void
    var body: some View {
        Button(action: press) { Image(systemName: icon).frame(width: 18, height: 18).contentShape(Rectangle()) }
            .buttonStyle(.borderless).help(t(tip)).accessibilityLabel(t(tip))
    }
}

/// What plays the recording, and how far the work has come.
struct BarView: View {
    @ObservedObject var session: Session
    @ObservedObject var player: Player
    private var length: Double { max(player.length > 0 ? player.length : session.state?.duration ?? 0, 0.1) }
    private var there: Bool { session.state?.recording != nil }

    var body: some View {
        VStack(spacing: 6) {
            HStack(spacing: 12) {
                Text(session.state?.note ?? "").foregroundStyle(Theme.muted).lineLimit(1).frame(maxWidth: .infinity, alignment: .leading)
                if (session.state?.doubtful ?? 0) > 0 {
                    Button(t("Next doubtful word")) { session.nextDoubt(nil) }.help(t("Go to the next word the model was unsure of (F8)"))
                }
                Button(t("Checked to here")) { session.checkedHere(nil) }.help(t("Mark the text above the cursor as checked (⌘Return)"))
            }.font(.callout).buttonStyle(.borderless)
            HStack(spacing: 12) {
                IconButton(icon: "gobackward.5", tip: "Five seconds back (⌥⌘←)") { session.fiveBack(nil) }
                Button { session.playStop(nil) } label: {
                    Image(systemName: player.playing ? "pause.fill" : "play.fill").font(.system(size: 15)).foregroundStyle(Theme.onFill)
                        .frame(width: 34, height: 34).background(Circle().fill(Theme.accent)).contentShape(Circle())
                }
                .buttonStyle(.plain).help(t(player.playing ? "Stop (Tab)" : "Play (Tab)")).accessibilityLabel(t(player.playing ? "Stop (Tab)" : "Play (Tab)"))
                IconButton(icon: "goforward.5", tip: "Five seconds on (⌥⌘→)") { session.fiveOn(nil) }
                Text(clock(player.time)).monospacedDigit().frame(minWidth: 52, alignment: .trailing)
                Slider(value: Binding(get: { min(player.time, length) }, set: { session.go(to: $0) }), in: 0...length)
                    .labelsHidden().accessibilityLabel(t("Place in the recording")).accessibilityValue(clock(player.time))
                Text(clock(length)).monospacedDigit().foregroundStyle(Theme.muted)
                IconButton(icon: "minus", tip: "Slower (⌃⌘−)") { session.slower(nil) }
                Text(String(format: "%.1f×", player.speed)).monospacedDigit()
                IconButton(icon: "plus", tip: "Faster (⌃⌘+)") { session.faster(nil) }
            }.disabled(!there)
        }
        .padding(.horizontal, 16).padding(.vertical, 9).background(Theme.raised)
    }
}
