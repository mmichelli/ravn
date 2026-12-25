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
                    }
                }.font(Theme.small).tint(Theme.accent).background(Theme.ground)
            }
    }
}

struct StartView: View {
    @ObservedObject var session: Session
    @State private var over = false
    init(session: Session) { self.session = session }
    private var recent: [Recent] { Array(session.recent.prefix(8)) }

    var body: some View {
        ScrollView {
            VStack(spacing: 24) {
                VStack(spacing: 12) {
                    Text(t("Drop a recording or a transcript")).font(Theme.heading(29)).multilineTextAlignment(.center).accessibilityAddTraits(.isHeader)
                    Text(t("Ravn writes down what is said, on this computer. Then you correct it while you listen."))
                        .font(Theme.reading).foregroundStyle(Theme.muted).multilineTextAlignment(.center).frame(maxWidth: 400)
                    HStack(spacing: 12) {
                        Button(t("Open a recording…")) { session.choose() }.mainButton().keyboardShortcut(.defaultAction).help(t("Open a recording or a transcript (⌘O)"))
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
            }.frame(maxWidth: 560).padding(24).frame(maxWidth: .infinity)
        }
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
            .background(RoundedRectangle(cornerRadius: 12).fill(Theme.raised).shadow(color: .black.opacity(0.22), radius: 10, y: 3))
            .frame(maxWidth: 520).padding(.horizontal, 24)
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

/// From the top: what is to be settled, what is looked for, the text, and what plays it.
struct EditView: View {
    @ObservedObject var session: Session
    let player: Player
    init(session: Session, player: Player) { self.session = session; self.player = player }

    var body: some View {
        GeometryReader { space in
            VStack(spacing: 0) {
                banner.transition(.move(edge: .top).combined(with: .opacity))
                if session.finding { FindView(session: session) }
                PaperView(paper: session.paper)
                    .overlay(alignment: .top) {
                        if let done = session.state?.progress { ProgressView(value: min(max(done, 0), 1)).progressViewStyle(.linear).accessibilityLabel(session.state?.note ?? "") }
                    }
                    // Over the text and never over the player.
                    .overlay(alignment: .bottom) {
                        VStack(spacing: 12) {
                            ToastView(session: session)
                            if session.isAway {
                                Button(t("Back to the sound")) { session.backToSound(nil) }.mainButton().buttonBorderShape(.capsule).controlSize(.large).transition(.opacity)
                            }
                        }.padding(.bottom, 16)
                    }
                PlayerView(session: session, player: player, narrow: space.size.width < 640)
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

/// What plays the recording: all of it as a line along the top edge, the controls, and last the line that says how far the work has come.
struct PlayerView: View {
    @ObservedObject var session: Session
    @ObservedObject var player: Player
    /// A narrow window gives up what is on the keyboard anyway.
    let narrow: Bool
    private var there: Bool { session.state?.recording != nil }
    private var playTip: String { player.playing ? "Stop (Tab)" : "Play (Tab)" }

    var body: some View {
        VStack(spacing: 0) {
            controls.disabled(!there).padding(.horizontal, 12).padding(.top, 12).padding(.bottom, 8)
            status.padding(.leading, 16).padding(.trailing, 8).padding(.bottom, 4)
        }
        .background(Theme.ground)
        .overlay(alignment: .top) {
            // The line lies on the edge; what can be taken hold of is higher than what is seen.
            if there { Drawn(view: session.whole).frame(height: Whole.handle).offset(y: (Whole.line - Whole.handle) / 2) } else { Divider() }
        }
    }

    private var controls: some View {
        HStack(spacing: 8) {
            if !narrow { IconButton(icon: "gobackward.5", tip: "Five seconds back (⌥⌘←)", size: 34) { session.fiveBack(nil) } }
            Button { session.playStop(nil) } label: {
                Image(systemName: player.playing ? "pause.fill" : "play.fill").font(.system(size: 14)).foregroundStyle(Theme.onFill)
                    .frame(width: 34, height: 34).background(Circle().fill(Theme.accent)).contentShape(Circle())
            }.buttonStyle(.plain).help(t(playTip)).accessibilityLabel(t(playTip))
            if !narrow { IconButton(icon: "goforward.5", tip: "Five seconds on (⌥⌘→)", size: 34) { session.fiveOn(nil) } }
            Text(clock(player.time)).monospacedDigit().frame(minWidth: 56)
            if there && session.hasWaves {
                Drawn(view: session.strip).frame(height: 32).help(t("Click to go there, drag to pull, scroll to see more or less"))
            } else { Spacer() }
            if !narrow { Text(clock(session.length)).monospacedDigit().foregroundStyle(Theme.muted) }
            Text(String(format: "%.1f×", player.speed)).monospacedDigit().frame(minWidth: 36)
            if !narrow {
                IconButton(icon: "minus", tip: "Slower (⌃⌘−)", size: 34) { session.slower(nil) }
                IconButton(icon: "plus", tip: "Faster (⌃⌘+)", size: 34) { session.faster(nil) }
            }
        }
    }

    private var status: some View {
        HStack(spacing: 12) {
            Text(session.state?.note ?? "").foregroundStyle(Theme.muted).lineLimit(1).frame(maxWidth: .infinity, alignment: .leading)
            if (session.state?.doubtful ?? 0) > 0 {
                Button { session.nextDoubt(nil) } label: { pressed("Next doubtful word") }.help(t("Go to the next word the model was unsure of (F8)"))
            }
            Button { session.checkedHere(nil) } label: { pressed("Checked to here") }.help(t("Mark the text above the cursor as checked (⌘Return)"))
        }.buttonStyle(.borderless)
    }
    private func pressed(_ text: String) -> some View { Text(t(text)).fontWeight(.semibold).lineLimit(1).fixedSize().frame(minHeight: 24).contentShape(Rectangle()) }
}
