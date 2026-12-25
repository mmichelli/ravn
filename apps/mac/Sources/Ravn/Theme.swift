import CoreText
import SwiftUI

/// What the user has chosen about how Ravn looks and plays: the same in every window.
final class Look: ObservableObject {
    static let shared = Look()
    /// The Mac's colours in place of Ravn's own.
    @Published var computer = false
    @Published var stepBack = 1.5
    func take(_ chosen: Chosen) {
        if computer != chosen.computer_colours { computer = chosen.computer_colours }
        if stepBack != chosen.step_back { stepBack = chosen.step_back }
    }
}

/// The colours the app wears: Ravn's own, as on Linux and the website, or the Mac's.  Light or dark follows the Mac.
enum Theme {
    private static var own: Bool { !Look.shared.computer }
    static var nsAccent: NSColor { own ? colour(0x8A3F74, 0xE0A3CC) : .controlAccentColor }
    static var accent: Color { Color(nsColor: nsAccent) }
    /// What stands on something filled with the accent.
    static var onFill: Color { own ? Color(nsColor: colour(0xFFFFFF, 0x14121C)) : .white }
    static var nsInk: NSColor { own ? colour(0x1E1A2B, 0xF0EEF5) : .labelColor }
    /// What stands beside the words: times, keys, hints.
    static var nsMuted: NSColor { own ? colour(0x5F5B6E, 0xABA6BA) : .secondaryLabelColor }
    static var muted: Color { Color(nsColor: nsMuted) }
    static var nsGround: NSColor { own ? colour(0xF5F5F2, 0x14121C) : .windowBackgroundColor }
    /// What the transcript is written on.
    static var nsPage: NSColor { own ? colour(0xFFFFFF, 0x1D1A28) : .textBackgroundColor }
    static var ground: Color { Color(nsColor: nsGround) }
    /// What opens over the page.
    static var raised: Color { Color(nsColor: own ? colour(0xFFFFFF, 0x292536) : .controlBackgroundColor) }

    /// The word being said, what is looked for, and the words the model was unsure of.
    static var said: NSColor { nsAccent.withAlphaComponent(0.24) }
    static let match = NSColor(srgbRed: 0.88, green: 0.67, blue: 0.24, alpha: 0.36)
    static let doubt = NSColor(srgbRed: 0.80, green: 0.55, blue: 0.15, alpha: 0.95)

    /// Colours for people, told apart in light and in dark, and by those who mix up red and green.
    private static let people: [NSColor] = [(0x2F63B0, 0x8FB1EA), (0x9A4A12, 0xE8A667), (0x1B7461, 0x6CCDB4), (0x8A3A86, 0xDE9BD9), (0x7A6200, 0xD9C24F), (0x4F5B6B, 0xB4BECB)].map { Theme.colour($0.0, $0.1) }
    static func person(_ who: Int) -> NSColor { people[max(0, who) % people.count] }

    /// The start page's title is set in Space Grotesk, as on the website.  The font travels inside the app.
    static func wearFonts() {
        guard let font = Bundle.main.url(forResource: "SpaceGrotesk-Bold", withExtension: "ttf", subdirectory: "fonts") else { return }
        _ = CTFontManagerRegisterFontsForURL(font as CFURL, .process, nil)
    }
    static func heading(_ size: CGFloat) -> Font { Font((NSFont(name: "SpaceGrotesk-Bold", size: size) ?? .systemFont(ofSize: size, weight: .bold)) as CTFont) }

    private static func colour(_ light: Int, _ dark: Int) -> NSColor {
        NSColor(name: nil) { look in
            let hex = look.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua ? dark : light
            return NSColor(srgbRed: CGFloat(hex >> 16 & 0xFF) / 255, green: CGFloat(hex >> 8 & 0xFF) / 255, blue: CGFloat(hex & 0xFF) / 255, alpha: 1)
        }
    }
}

/// With the Mac set to less motion, nothing moves.
enum Motion {
    static let change = 0.2
    static var moves: Bool { !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion }
    static var animation: Animation? { moves ? .easeOut(duration: change) : nil }
}

extension View {
    /// The button most people press next.
    func mainButton() -> some View { buttonStyle(.borderedProminent).tint(Theme.accent).foregroundStyle(Theme.onFill) }
}
