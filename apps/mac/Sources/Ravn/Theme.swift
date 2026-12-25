import CoreText
import SwiftUI

/// What the user has chosen about how Ravn looks and plays: the same in every window.
final class Look: ObservableObject {
    static let shared = Look()
    /// The Mac's colours in place of Ravn's own.
    @Published var computer = false
    @Published var stepBack = 1.5
    @Published var folders: Folders?
    func take(_ chosen: Chosen) {
        if computer != chosen.computer_colours { computer = chosen.computer_colours }
        if stepBack != chosen.step_back { stepBack = chosen.step_back }
    }
}

/// The colours of docs/design-system.md, where they are changed first, or the Mac's.  Light or dark follows the Mac.
enum Theme {
    private static var own: Bool { !Look.shared.computer }
    static var nsAccent: NSColor { own ? colour(0x8A3F74, 0xE0A3CC) : .controlAccentColor }
    static var accent: Color { Color(nsColor: nsAccent) }
    /// What stands on something filled with the accent.
    static var onFill: Color { own ? Color(nsColor: colour(0xFFFFFF, 0x14121C)) : .white }
    static var nsInk: NSColor { own ? colour(0x1E1A2B, 0xF0EEF5) : .labelColor }
    /// What stands beside the words: times, keys, hints.
    static var nsMuted: NSColor { own ? colour(0x1E1A2B, 0xF0EEF5, 0.62, 0.62) : .secondaryLabelColor }
    static var muted: Color { Color(nsColor: nsMuted) }
    static var quiet: Color { Color(nsColor: nsQuiet) }
    static var nsGround: NSColor { own ? colour(0xF5F5F2, 0x14121C) : .windowBackgroundColor }
    /// The waves, and what is still to be played.
    static var nsQuiet: NSColor { own ? colour(0x1E1A2B, 0xF0EEF5, 0.38, 0.38) : .tertiaryLabelColor }
    static var ground: Color { Color(nsColor: nsGround) }
    /// What opens over the page.
    static var raised: Color { Color(nsColor: own ? colour(0xFFFFFF, 0x292536) : .controlBackgroundColor) }

    /// The word being said, what is looked for, and the words the model was unsure of.
    static var said: NSColor {
        if own { return colour(0x8A3F74, 0xE0A3CC, 0.18, 0.30) }
        return NSColor(name: nil) { look in NSColor.controlAccentColor.withAlphaComponent(look.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua ? 0.30 : 0.18) }
    }
    static let match = Theme.colour(0xE0AA3C, 0xE0AA3C, 0.38, 0.34)
    /// The one that has been gone to.
    static let matchNow = Theme.colour(0xE0961E, 0xE0961E, 0.80, 0.70)
    static let doubt = Theme.colour(0xCC8C26, 0xCC8C26)

    /// Colours for people, told apart in light and in dark, and by those who mix up red and green.
    private static let people: [NSColor] = [(0x2F63B0, 0x8FB1EA), (0x9A4A12, 0xE8A667), (0x1B7461, 0x6CCDB4), (0xB0342C, 0xF2958C), (0x7A6200, 0xD9C24F), (0x4F5B6B, 0xB4BECB)].map { Theme.colour($0.0, $0.1) }
    /// The sizes of type: what stands beside the text, the text, and the heading of a dialog.
    static let small = Font.system(size: 14), reading = Font.system(size: 17), title = Font.system(size: 20, weight: .bold)
    static func person(_ who: Int) -> NSColor { people[max(0, who) % people.count] }

    /// The start page's title is set in Space Grotesk, as on the website.  The font travels inside the app.
    static func wearFonts() {
        guard let font = Bundle.main.url(forResource: "SpaceGrotesk-Bold", withExtension: "ttf", subdirectory: "fonts") else { return }
        _ = CTFontManagerRegisterFontsForURL(font as CFURL, .process, nil)
    }
    static func heading(_ size: CGFloat) -> Font { Font((NSFont(name: "SpaceGrotesk-Bold", size: size) ?? .systemFont(ofSize: size, weight: .bold)) as CTFont) }

    private static func colour(_ light: Int, _ dark: Int, _ lightAlpha: CGFloat = 1, _ darkAlpha: CGFloat = 1) -> NSColor {
        NSColor(name: nil) { look in
            let night = look.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua, hex = night ? dark : light
            return NSColor(srgbRed: CGFloat(hex >> 16 & 0xFF) / 255, green: CGFloat(hex >> 8 & 0xFF) / 255, blue: CGFloat(hex & 0xFF) / 255, alpha: night ? darkAlpha : lightAlpha)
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
    func mainButton() -> some View { buttonStyle(.borderedProminent).tint(Theme.accent).foregroundStyle(Theme.onFill).fontWeight(.semibold) }
}
